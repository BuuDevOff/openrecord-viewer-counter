//! The plugin in OpenRecord's own plugin host: packaged, signed, installed
//! and run as a user would have it, told the viewers, and asked for its
//! pictures.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use openrecord_application::ports::plugin_host::PluginHostPort;
use openrecord_application::ports::plugin_pictures::{PluginPicture, PluginPictures, PluginView};
use openrecord_application::ports::viewers::{PlatformViewers, Viewers};
use openrecord_domain::platform::PlatformId;
use openrecord_domain::plugin::PluginId;
use openrecord_media_core::VideoFrame;
use openrecord_plugins::host::{HostConfig, PackageHost};
use openrecord_plugins::manifest::Target;
use openrecord_plugins::pack::pack;
use openrecord_plugins::runtime::PluginRuntime;
use openrecord_plugins::signature::SigningKey;
use openrecord_plugins::trust::{Publisher, TrustStore};

const PATIENCE: Duration = Duration::from_secs(60);

struct Installed {
    root: PathBuf,
    runtime: PluginRuntime,
    id: PluginId,
    start: Instant,
}

impl Installed {
    fn new() -> Self {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("in-openrecord");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let key = SigningKey::from_seed(&[7; 32]);
        let program = PathBuf::from(env!("CARGO_BIN_EXE_viewer-counter"));
        let programs = [(Target::current().unwrap(), program)];
        let description = Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin.json");
        let package = pack(&description, &programs, &root.join("package"), &key).unwrap();
        let publisher = Publisher {
            name: "The test".into(),
            key: key.public_key(),
            id_prefix: None,
        };
        let trust = TrustStore::new(None, vec![publisher]).unwrap();
        let host = PackageHost::open(HostConfig::new(root.join("data"), trust)).unwrap();
        let review = host.review(&package).unwrap();
        let id = review.manifest.id.clone();
        assert_eq!(
            review.manifest.version.to_string(),
            env!("CARGO_PKG_VERSION")
        );
        let asked = review.manifest.capabilities.clone();
        host.install(review, &asked).unwrap();
        Self {
            root,
            runtime: PluginRuntime::new(Arc::new(host), Arc::default()),
            id,
            start: Instant::now(),
        }
    }

    fn view(&self, settings: &[(&str, &str)]) -> PluginView {
        let settings = settings.iter();
        PluginView {
            plugin: self.id.clone(),
            settings: settings
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
        }
    }

    /// Ask as a scene does, at each frame, until `done` with the picture.
    fn look(&self, view: &PluginView, what: &str, mut done: impl FnMut(&[u8], u32, u32) -> bool) {
        let deadline = Instant::now() + PATIENCE;
        loop {
            self.runtime.want(view, self.start.elapsed());
            if let PluginPicture::Frame(VideoFrame::Cpu {
                data,
                width,
                height,
                ..
            }) = self.runtime.shown(view).1
            {
                if done(&data, width, height) {
                    return;
                }
            }
            assert!(Instant::now() < deadline, "{what} never came");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn has(picture: &[u8], color: [u8; 3]) -> bool {
    let near = |a: u8, b: u8| a.abs_diff(b) < 6;
    let same = |p: &&[u8; 4]| p[3] == 255 && (0..3).all(|n| near(p[n], color[n]));
    picture.as_chunks::<4>().0.iter().filter(same).count() > 300
}

const TWITCH: [u8; 3] = [0x91, 0x46, 0xff];
const YOUTUBE: [u8; 3] = [0xff, 0, 0];

#[test]
fn each_source_shows_its_own_platform() {
    let plugin = Installed::new();
    plugin.runtime.set_enabled(&plugin.id, true).unwrap();
    let deadline = Instant::now() + PATIENCE;
    while plugin.runtime.settings(&plugin.id).is_empty() {
        assert!(
            Instant::now() < deadline,
            "no setting was offered: {:?}",
            plugin.runtime.installed().unwrap()[0].status
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(plugin.runtime.counts_viewers());

    let live = |platform: &str, count| PlatformViewers {
        platform: PlatformId::new(platform),
        viewers: Viewers::Live(count),
    };
    plugin
        .runtime
        .tell_viewers(&[live("twitch", 847), live("youtube", 1284)]);
    let twitch = plugin.view(&[("shows", "twitch")]);
    let youtube = plugin.view(&[("shows", "youtube")]);
    plugin.look(&twitch, "Twitch alone", |picture, _, height| {
        height == 160 && has(picture, TWITCH) && !has(picture, YOUTUBE)
    });
    plugin.look(&youtube, "YouTube alone", |picture, _, _| {
        has(picture, YOUTUBE) && !has(picture, TWITCH)
    });
    // Nothing set: both, side by side.
    let mut wide = 0;
    plugin.look(&plugin.view(&[]), "both", |picture, width, _| {
        wide = width;
        has(picture, YOUTUBE) && has(picture, TWITCH)
    });
    // More viewers, one more figure: the picture grows.
    plugin
        .runtime
        .tell_viewers(&[live("twitch", 1847), live("youtube", 1284)]);
    plugin.look(&plugin.view(&[]), "a thousand more", |_, width, _| {
        width > wide
    });

    // The user's own logo, a green square, in place of the platform's.
    let logo = plugin.root.join("mine.svg.png");
    let mut square = resvg::tiny_skia::Pixmap::new(32, 32).unwrap();
    square.fill(resvg::tiny_skia::Color::from_rgba8(0, 200, 80, 255));
    square.save_png(&logo).unwrap();
    let own = plugin.view(&[("shows", "twitch"), ("logo", logo.to_str().unwrap())]);
    plugin.look(&own, "the user's logo", |picture, _, _| {
        has(picture, [0, 200, 80]) && !has(picture, TWITCH)
    });
    plugin.runtime.shut_down();
    let _ = std::fs::remove_dir_all(&plugin.root);
}
