//! What the user can set on each source that shows the counter.

use std::collections::BTreeMap;

use openrecord_plugins::protocol::settings::{Choice, Label, Setting};

use crate::platforms::{Platform, PLATFORMS};

/// What a source shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shows {
    /// One counter per platform streamed to.
    Each,
    /// One counter, every platform added up.
    Total,
    /// One platform.
    One(&'static Platform),
}

/// What is behind the counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    Dark,
    Light,
    Clear,
}

/// The settings of one source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub shows: Shows,
    pub back: Back,
    /// The logos in the colours of the platforms.
    pub colored: bool,
    /// 12.3K rather than 12 345.
    pub short: bool,
    /// The counters one under the other.
    pub stacked: bool,
    /// The user's own logo, a file in the plugin's data folder.
    pub logo: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shows: Shows::Each,
            back: Back::Dark,
            colored: true,
            short: false,
            stacked: false,
            logo: None,
        }
    }
}

impl Settings {
    /// Read what OpenRecord hands over: a value for each setting offered.
    pub fn read(values: &BTreeMap<String, String>) -> Self {
        let value = |key: &str| values.get(key).map_or("", String::as_str);
        let on = |key: &str| value(key) == "true";
        Self {
            shows: match value("shows") {
                "total" => Shows::Total,
                id => Platform::of(id).map_or(Shows::Each, Shows::One),
            },
            back: match value("back") {
                "light" => Back::Light,
                "clear" => Back::Clear,
                _ => Back::Dark,
            },
            colored: on("colored"),
            short: on("short"),
            stacked: on("stacked"),
            logo: Some(value("logo").to_owned()).filter(|logo| !logo.is_empty()),
        }
    }
}

/// A text in English and in French.
fn label(english: &str, french: &str) -> Label {
    Label::from([
        ("en".to_owned(), english.to_owned()),
        ("fr".to_owned(), french.to_owned()),
    ])
}

fn option(value: &str, english: &str, french: &str) -> Choice {
    Choice {
        value: value.to_owned(),
        label: label(english, french),
    }
}

/// What the plugin offers when it starts.
pub fn offered() -> Vec<Setting> {
    let mut shows = vec![
        option("each", "Each platform", "Chaque plateforme"),
        option("total", "The total", "Le total"),
    ];
    let platforms = PLATFORMS.iter();
    shows.extend(platforms.map(|one| option(one.id, one.name, one.name)));
    let toggle = |key: &str, label: Label, default| Setting::Toggle {
        key: key.to_owned(),
        label,
        default,
    };
    vec![
        Setting::Choice {
            key: "shows".to_owned(),
            label: label("Shows", "Affiche"),
            options: shows,
            default: "each".to_owned(),
        },
        Setting::Choice {
            key: "back".to_owned(),
            label: label("Background", "Fond"),
            options: vec![
                option("dark", "Dark", "Sombre"),
                option("light", "Light", "Clair"),
                option("clear", "None", "Aucun"),
            ],
            default: "dark".to_owned(),
        },
        toggle(
            "colored",
            label("Logos in colour", "Logos en couleur"),
            true,
        ),
        toggle(
            "short",
            label("Short numbers (12.3K)", "Nombres courts (12.3K)"),
            false,
        ),
        toggle(
            "stacked",
            label("One under the other", "Les uns sous les autres"),
            false,
        ),
        Setting::Picture {
            key: "logo".to_owned(),
            label: label("Your own logo", "Votre propre logo"),
        },
    ]
}

#[cfg(test)]
mod tests {
    use openrecord_plugins::protocol::settings::read_settings;

    use super::*;

    #[test]
    fn openrecord_accepts_what_is_offered_and_its_first_values_are_the_default() {
        let offered = read_settings(&offered()).expect("settings OpenRecord takes");
        let none = BTreeMap::new();
        let first = offered
            .iter()
            .map(|one| (one.key.clone(), one.value_in(&none)));
        assert_eq!(Settings::read(&first.collect()), Settings::default());
    }

    #[test]
    fn each_platform_can_be_chosen_alone() {
        for platform in &PLATFORMS {
            let values = [("shows".to_owned(), platform.id.to_owned())].into();
            assert_eq!(Settings::read(&values).shows, Shows::One(platform));
        }
    }
}
