//! The platforms the counter knows, with their logo and colour.

/// One platform.
#[derive(Debug, PartialEq, Eq)]
pub struct Platform {
    /// What OpenRecord calls it.
    pub id: &'static str,
    /// Its name, for the settings.
    pub name: &'static str,
    /// The colour of its logo.
    pub color: &'static str,
    /// The logo, a 24 x 24 SVG with one path.
    svg: &'static str,
}

/// Every platform, in the order the settings list them.
pub const PLATFORMS: [Platform; 6] = [
    Platform {
        id: "youtube",
        name: "YouTube",
        color: "#ff0000",
        svg: include_str!("../logos/youtube.svg"),
    },
    Platform {
        id: "tiktok",
        name: "TikTok",
        color: "",
        svg: include_str!("../logos/tiktok.svg"),
    },
    Platform {
        id: "twitch",
        name: "Twitch",
        color: "#9146ff",
        svg: include_str!("../logos/twitch.svg"),
    },
    Platform {
        id: "kick",
        name: "Kick",
        color: "#53fc19",
        svg: include_str!("../logos/kick.svg"),
    },
    Platform {
        id: "instagram",
        name: "Instagram",
        color: "#ff0069",
        svg: include_str!("../logos/instagram.svg"),
    },
    Platform {
        id: "facebook",
        name: "Facebook",
        color: "#0866ff",
        svg: include_str!("../logos/facebook.svg"),
    },
];

impl Platform {
    /// The platform OpenRecord calls `id`.
    pub fn of(id: &str) -> Option<&'static Self> {
        PLATFORMS.iter().find(|platform| platform.id == id)
    }

    /// The path of its logo.
    pub fn path(&self) -> &'static str {
        let after = self.svg.split_once(" d=\"").map_or("", |(_, after)| after);
        after.split_once('"').map_or("", |(path, _)| path)
    }
}
