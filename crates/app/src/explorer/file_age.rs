use std::time::{Duration, SystemTime};

use gpui::{Rgba, SharedString};
use rust_i18n::t;

use crate::theme;

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
const WEEK: u64 = 7 * DAY;
const MONTH: u64 = 30 * DAY;
const YEAR: u64 = 365 * DAY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AgeBand {
    Fresh,
    Recent,
    Weeks,
    Months,
    HalfYear,
    Oldest,
}

#[derive(Clone, Debug)]
pub(crate) struct FileAge {
    label: SharedString,
    band: AgeBand,
}

impl FileAge {
    pub(crate) fn now(modified: Option<SystemTime>) -> Self {
        Self::at(SystemTime::now(), modified)
    }

    fn at(now: SystemTime, modified: Option<SystemTime>) -> Self {
        let Some(modified) = modified else {
            return Self {
                label: t!("file_age.unknown").into_owned().into(),
                band: AgeBand::Oldest,
            };
        };
        let age = now.duration_since(modified).unwrap_or(Duration::ZERO);
        Self {
            label: label(age),
            band: band(age),
        }
    }

    pub(crate) fn label(&self) -> SharedString {
        self.label.clone()
    }

    pub(crate) fn wash(&self) -> Rgba {
        let color = match self.band {
            AgeBand::Fresh => Rgba {
                r: 0.90,
                g: 0.16,
                b: 0.13,
                a: 1.0,
            },
            AgeBand::Recent => Rgba {
                r: 0.95,
                g: 0.43,
                b: 0.12,
                a: 1.0,
            },
            AgeBand::Weeks => Rgba {
                r: 0.86,
                g: 0.70,
                b: 0.12,
                a: 1.0,
            },
            AgeBand::Months => Rgba {
                r: 0.25,
                g: 0.64,
                b: 0.31,
                a: 1.0,
            },
            AgeBand::HalfYear => Rgba {
                r: 0.10,
                g: 0.58,
                b: 0.68,
                a: 1.0,
            },
            AgeBand::Oldest => Rgba {
                r: 0.20,
                g: 0.39,
                b: 0.83,
                a: 1.0,
            },
        };
        Rgba {
            a: if theme::is_dark() { 0.24 } else { 0.14 },
            ..color
        }
    }
}

fn band(age: Duration) -> AgeBand {
    match age.as_secs() {
        secs if secs < DAY => AgeBand::Fresh,
        secs if secs < WEEK => AgeBand::Recent,
        secs if secs < MONTH => AgeBand::Weeks,
        secs if secs < 180 * DAY => AgeBand::Months,
        secs if secs < YEAR => AgeBand::HalfYear,
        _ => AgeBand::Oldest,
    }
}

fn label(age: Duration) -> SharedString {
    let secs = age.as_secs();
    let count = |unit: u64| usize::try_from(secs / unit).unwrap_or(usize::MAX).max(1);
    match secs {
        secs if secs < MINUTE => t!("home.just_now").into_owned().into(),
        secs if secs < HOUR => tn!("home.minutes_ago", count(MINUTE)).into_owned().into(),
        secs if secs < DAY => tn!("home.hours_ago", count(HOUR)).into_owned().into(),
        secs if secs < 2 * DAY => t!("home.yesterday").into_owned().into(),
        secs if secs < WEEK => tn!("home.days_ago", count(DAY)).into_owned().into(),
        secs if secs < MONTH => tn!("file_age.weeks_ago", count(WEEK)).into_owned().into(),
        secs if secs < YEAR => tn!("file_age.months_ago", count(MONTH)).into_owned().into(),
        _ => tn!("file_age.years_ago", count(YEAR)).into_owned().into(),
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::{AgeBand, DAY, FileAge, MONTH, WEEK, YEAR};

    #[test]
    fn age_bands_have_fixed_time_boundaries() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(2 * YEAR);
        let band_at = |age| FileAge::at(now, Some(now - Duration::from_secs(age))).band;
        assert_eq!(band_at(0), AgeBand::Fresh);
        assert_eq!(band_at(DAY - 1), AgeBand::Fresh);
        assert_eq!(band_at(DAY), AgeBand::Recent);
        assert_eq!(band_at(WEEK), AgeBand::Weeks);
        assert_eq!(band_at(MONTH), AgeBand::Months);
        assert_eq!(band_at(180 * DAY), AgeBand::HalfYear);
        assert_eq!(band_at(YEAR), AgeBand::Oldest);
    }

    #[test]
    fn missing_and_future_times_are_oldest_and_fresh() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(YEAR);
        let unknown = FileAge::at(now, None);
        assert_eq!(unknown.band, AgeBand::Oldest);
        assert_eq!(
            unknown.label(),
            rust_i18n::t!("file_age.unknown").into_owned()
        );

        let future = FileAge::at(now, Some(now + Duration::from_secs(60)));
        assert_eq!(future.band, AgeBand::Fresh);
        assert_eq!(future.label(), rust_i18n::t!("home.just_now").into_owned());
    }

    #[test]
    fn long_ages_are_shown_as_elapsed_time() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(2 * YEAR);
        let age = FileAge::at(now, Some(now - Duration::from_secs(2 * YEAR)));
        assert_eq!(age.label(), tn!("file_age.years_ago", 2).into_owned());
    }
}
