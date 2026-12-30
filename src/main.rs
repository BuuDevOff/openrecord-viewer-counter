//! Shows how many people watch your streams, as a source of an OpenRecord
//! scene.
//!
//! OpenRecord starts this program, tells it the viewers of each platform,
//! and asks it for pictures. Each source of the scene that shows the plugin
//! has settings of its own, and so a picture of its own: one can show
//! Twitch, another YouTube.

mod counts;
mod digits;
mod draw;
mod platforms;
mod settings;

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use openrecord_plugins::protocol::settings::Audience;
use openrecord_plugins::sdk::{Draw, Event, PluginSession, SdkError};

use crate::counts::Running;
use crate::draw::Counter;
use crate::settings::Settings;

/// The same as in `plugin.json`: OpenRecord checks.
const PLUGIN_ID: &str = "studio.openrecord.viewer-counter";
const PLUGIN_VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    match run() {
        Ok(()) | Err(SdkError::Shutdown) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

/// One source of a scene.
#[derive(Default)]
struct Source {
    settings: Settings,
    running: Running,
    /// What was drawn last: nothing is drawn again until it changes.
    drawn: Option<Vec<Counter>>,
}

fn run() -> Result<(), SdkError> {
    let (input, output) = (io::stdin().lock(), io::stdout().lock());
    let mut session = PluginSession::connect(input, output, PLUGIN_ID, PLUGIN_VERSION)?;
    session.offer_settings(settings::offered())?;
    let mut told: Vec<Audience> = Vec::new();
    let mut sources: BTreeMap<u32, Source> = BTreeMap::new();
    loop {
        match session.next_event()? {
            Event::Viewers(viewers) => told = viewers,
            Event::PictureSettings { picture, settings } => {
                let source = Source {
                    settings: Settings::read(&settings),
                    ..Source::default()
                };
                sources.insert(picture, source);
            }
            Event::PictureEnd(picture) => {
                sources.remove(&picture);
            }
            Event::Draw(asked) => {
                let source = sources.entry(asked.picture).or_default();
                answer(&mut session, asked, source, &told)?;
            }
            Event::Shutdown | Event::Closed => return Ok(()),
            _ => {}
        }
    }
}

/// Answer with the picture of `source`, or that nothing changed.
fn answer<R: io::Read, W: io::Write>(
    session: &mut PluginSession<R, W>,
    asked: Draw,
    source: &mut Source,
    told: &[Audience],
) -> Result<(), SdkError> {
    let wanted = counts::counters(told, &source.settings);
    let counters = source.running.at(asked.time_us, wanted);
    if source.drawn.as_ref() == Some(&counters) {
        return session.no_frame(asked);
    }
    // The program starts in its data folder, where the user's logo is.
    let picture = draw::draw(&counters, &source.settings, PathBuf::from("."));
    source.drawn = Some(counters);
    match picture {
        Some(picture) => session.frame(asked, picture.width, picture.height, &picture.rgba),
        None => session.no_frame(asked),
    }
}
