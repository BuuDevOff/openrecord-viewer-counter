//! What each source shows of the viewers OpenRecord tells, and how a number
//! runs to the next one.

use openrecord_plugins::protocol::settings::{Audience, OnAir};

use crate::draw::Counter;
use crate::platforms::Platform;
use crate::settings::{Settings, Shows};

/// How long a number takes to the next one, in microseconds.
const RUN_US: u64 = 700_000;

/// The counters `settings` asks for, from what OpenRecord told last.
pub fn counters(told: &[Audience], settings: &Settings) -> Vec<Counter> {
    let count = |of: &Audience| of.viewers.filter(|_| of.state == OnAir::Live);
    match settings.shows {
        Shows::Each => {
            let known = told.iter().filter_map(|of| {
                let platform = Platform::of(&of.platform)?;
                Some(Counter {
                    platform: Some(platform),
                    count: count(of),
                })
            });
            let known: Vec<Counter> = known.collect();
            if known.is_empty() {
                // No channel yet: the total says where the counter stands.
                return vec![Counter {
                    platform: None,
                    count: None,
                }];
            }
            known
        }
        Shows::Total => {
            let counts: Vec<u64> = told.iter().filter_map(count).collect();
            vec![Counter {
                platform: None,
                count: (!counts.is_empty()).then(|| counts.iter().sum()),
            }]
        }
        Shows::One(platform) => vec![Counter {
            platform: Some(platform),
            count: told
                .iter()
                .find(|of| of.platform == platform.id)
                .and_then(count),
        }],
    }
}

/// Counters on their way from one number to the next.
#[derive(Debug, Default)]
pub struct Running {
    from: Vec<Counter>,
    to: Vec<Counter>,
    since_us: u64,
}

impl Running {
    /// What to show at `now_us` when the numbers are `wanted`.
    pub fn at(&mut self, now_us: u64, wanted: Vec<Counter>) -> Vec<Counter> {
        if wanted != self.to {
            self.from = self.shown(now_us);
            self.to = wanted;
            self.since_us = now_us;
        }
        self.shown(now_us)
    }

    fn shown(&self, now_us: u64) -> Vec<Counter> {
        let passed = now_us.saturating_sub(self.since_us).min(RUN_US);
        let left = 1.0 - passed as f64 / RUN_US as f64;
        // Fast at first, then slower.
        let along = 1.0 - left.powi(3);
        let run = |to: &Counter| {
            let mut from = self.from.iter();
            let from = from.find(|from| from.platform == to.platform)?.count?;
            let (from, to) = (from as f64, to.count? as f64);
            Some((from + (to - from) * along).round() as u64)
        };
        let counters = self.to.iter().map(|to| Counter {
            platform: to.platform,
            // From nothing known, the number is there at once.
            count: run(to).or(to.count),
        });
        counters.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(platform: &str, state: OnAir, viewers: Option<u64>) -> Audience {
        Audience {
            platform: platform.to_owned(),
            state,
            viewers,
        }
    }

    fn numbers(counters: &[Counter]) -> Vec<Option<u64>> {
        counters.iter().map(|one| one.count).collect()
    }

    fn showing(shows: Shows) -> Settings {
        Settings {
            shows,
            ..Settings::default()
        }
    }

    #[test]
    fn a_source_shows_each_platform_the_total_or_one() {
        let all = [
            told("twitch", OnAir::Live, Some(120)),
            told("youtube", OnAir::Live, Some(30)),
            told("tiktok", OnAir::Unknown, None),
            told("vimeo", OnAir::Unknown, None),
        ];
        let each = counters(&all, &showing(Shows::Each));
        assert_eq!(numbers(&each), [Some(120), Some(30), None]);
        assert_eq!(
            numbers(&counters(&all, &showing(Shows::Total))),
            [Some(150)]
        );
        let youtube = Shows::One(Platform::of("youtube").unwrap());
        assert_eq!(numbers(&counters(&all, &showing(youtube))), [Some(30)]);
        let kick = Shows::One(Platform::of("kick").unwrap());
        assert_eq!(numbers(&counters(&all, &showing(kick))), [None]);
    }

    #[test]
    fn off_air_there_is_no_number() {
        let off = [told("twitch", OnAir::Offline, None)];
        assert_eq!(numbers(&counters(&off, &showing(Shows::Each))), [None]);
        assert_eq!(numbers(&counters(&off, &showing(Shows::Total))), [None]);
        assert_eq!(numbers(&counters(&[], &showing(Shows::Each))), [None]);
    }

    #[test]
    fn a_number_runs_to_the_next_and_stops_there() {
        let one = |count| {
            vec![Counter {
                platform: None,
                count,
            }]
        };
        let mut running = Running::default();
        assert_eq!(running.at(0, one(Some(100))), one(Some(100)), "at once");
        assert_eq!(running.at(1_000_000, one(Some(200))), one(Some(100)));
        let half = running.at(1_000_000 + RUN_US / 2, one(Some(200)))[0].count;
        assert!(half > Some(150) && half < Some(200), "{half:?}");
        let end = 1_000_000 + RUN_US;
        assert_eq!(running.at(end, one(Some(200))), one(Some(200)));
        assert_eq!(running.at(end + 1, one(None)), one(None));
    }
}
