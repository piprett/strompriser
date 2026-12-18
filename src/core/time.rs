//! Abstraction layer on top of time libraries such as chrono or jiff.
// This makes it easier to update the underlaying library in the future, whilst replacing minimal code.
// Also allows for more ergonomic use as it is designed for this project specifically, reducing the use of [Result]s.

use jiff::{
    SignedDuration, SpanRelativeTo, Timestamp, Unit, ZonedDateTime,
    civil::{DateTime, Weekday, datetime},
};
use std::ops::{Add, Mul};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TimeError {
    #[error("The time string given was not parsable: {0}")]
    TimeNotParsable(#[from] jiff::Error),
}

/// Abstraction for a duration, preventing interaction with the underlaying type's API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Duration(SignedDuration);
/// A duration of 1 second. Useful for [Time::plus].
pub const DURATION_1SEC: Duration = Duration(SignedDuration::from_secs(1));
/// A duration of 15 minutes. Useful for [Time::plus].
pub const DURATION_15MIN: Duration = Duration(SignedDuration::from_mins(15));
/// A duration of one hour. Useful for [Time::plus].
pub const DURATION_HOUR: Duration = Duration(SignedDuration::from_hours(1));
/// A duration of 24 hours (one day). Useful for [Time::plus].
pub const DURATION_24HOUR: Duration = Duration(SignedDuration::from_hours(24));

impl Mul<i32> for Duration {
    type Output = Duration;

    fn mul(self, rhs: i32) -> Self::Output {
        Duration(self.0 * rhs)
    }
}

impl Add<Duration> for Duration {
    type Output = Duration;

    fn add(self, rhs: Duration) -> Self::Output {
        Duration(self.0 + rhs.0)
    }
}

impl PartialOrd for Duration {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Duration {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

impl Duration {
    pub fn to_std(&self) -> std::time::Duration {
        self.0.unsigned_abs()
    }
}

/// An instant point in time, stored in the Europe/Oslo timezone.
/// Microseconds or smaller are not accounted for, as those are insignificant for our usecases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Time(DateTime);

impl Time {
    /// Creates a new point in time ([Time]) for the current instant.
    /// Based on the configured date and time of the server.
    pub fn now() -> Self {
        Time(
            ZonedDateTime::now()
                .round(Unit::Second)
                .expect("rounding to seconds should never fail")
                .in_tz("Europe/Oslo") // Edits the time to become Europe/Oslo
                .expect("norwegian timezone must exist")
                .datetime(),
        )
    }

    /// Creates a new point in time ([Time]) based on the provided date of format yyyy-mm-dd.
    /// One-indexed, meaning the first day of the year is yyyy-01-01, NOT yyyy-00-00.
    /// The clock of the day is set to midnight. Designed to be used in conjuction with [Time::clock].
    pub fn date(yyyy: i16, mm: i8, dd: i8) -> Self {
        Time(datetime(yyyy, mm, dd, 00, 00, 00, 00))
    }

    /// Returns a new [Time] with the hour, minutes, and seconds updated.
    /// Keep in mind microseconds are set to zero as those are insignificant for our usecases.
    /// Can ergonomically be used together with [Time::date].
    pub fn clock(&self, hh: i8, mm: i8, ss: i8) -> Self {
        Time(
            self.0
                .with()
                .hour(hh)
                .minute(mm)
                .second(ss)
                .nanosecond(0)
                .build()
                .expect("should always be able to build clock"),
        )
    }

    /// Parses the input string into [Time], when the input is a date in ISO format.
    /// Hours, minutes, and seconds are all set to zero.
    pub fn parse_date_iso(input: &str) -> Self {
        let mut split = input.split("-");

        Time::date(
            split.next().unwrap().parse::<i16>().unwrap(),
            split.next().unwrap().parse::<i8>().unwrap(),
            split.next().unwrap().parse::<i8>().unwrap(),
        )
    }

    pub fn parse_datetime_iso(input: &str) -> Result<Self, TimeError> {
        let timestamp: Timestamp = input.parse()?;
        Ok(Time(
            timestamp
                .in_tz("Europe/Oslo") // Edits the time to become Europe/Oslo
                .expect("norwegian timezone must exist")
                .datetime(),
        ))
    }

    /// Finds the start of the day for Europe/Oslo timezone.
    /// Returns a new [Time] with clock set to 00:00:00'0000.
    pub fn start_of_day(&self) -> Self {
        Time(self.0.start_of_day())
    }

    /// Adds the [Duration] (positive or negative) to the [Time].
    pub fn plus(&self, duration: Duration) -> Self {
        Time(self.0 + duration.0)
    }

    /// Formats the [Time]'s date in the format of yyyy-mm-dd (ISO standard for dates).
    pub fn format_date_iso(&self) -> String {
        self.0.strftime("%Y-%m-%d").to_string()
    }

    /// Formats the [Time] with the supplied pattern.
    /// Supports %Y (year) %m (month) %d (day) %H (hour) %M (minute) %S (second).
    /// Those format placeholders are padded with zero.
    pub fn format(&self, pattern: &str) -> String {
        self.0.strftime(pattern).to_string()
    }

    /// Formats the [Time] with the supplied pattern, **in UTC**.
    /// Supports the same placeholders as [Time::format].
    pub fn format_utc(&self, pattern: &str) -> String {
        self.0
            .in_tz("Europe/Oslo")
            .expect("should always be able to convert to Europe/Oslo")
            .in_tz("UTC")
            .expect("should always be convertable to UTC")
            .strftime(pattern)
            .to_string()
    }

    /// Gets the hour of the [Time], zero-indexed (0-23).
    pub fn get_hour(&self) -> i8 {
        self.0.hour()
    }

    /// Returns whether or not the [Time] is during the weekend.
    /// Weekend is defined as Saturday and Sunday.
    pub fn is_weekend(&self) -> bool {
        matches!(self.0.weekday(), Weekday::Saturday | Weekday::Sunday)
    }

    /// Finds the hours between two [Time]s.
    /// If the two [Time]s are in the same hour, only that one hour will be returned.
    /// If the end is at hh:00:00, it will not include that hour (it assumes it is the end of the previous hour).
    /// The code assumes the start (self) is before the parameter `end`.
    pub fn hours_between(&self, end: &Time) -> Vec<Time> {
        let mut hours = Vec::new();

        // Round down to the start of the hour
        let mut current = self.clock(self.0.hour(), 0, 0);

        while &current <= end {
            hours.push(current);
            current = current.plus(DURATION_HOUR);
        }

        // If `end` is exactly on the hour, treat it as exclusive
        if end.0.minute() == 0 && end.0.second() == 0 {
            hours.pop();
        }

        hours
    }

    /// Returns the [Duration] of difference between the two [Time]s.
    /// The [self] can be before or after the [Time], the difference is positive regardless.
    pub fn diff(&self, other: &Time) -> Duration {
        Duration(
            (self.0 - other.0)
                .abs()
                .to_duration(SpanRelativeTo::days_are_24_hours())
                .expect("duration is positive due to using abs"),
        )
    }
}

impl PartialOrd<Time> for Time {
    fn partial_cmp(&self, other: &Time) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Time {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    // Time::now

    #[gtest]
    fn test_now_reasonable_year() {
        let now = Time::now();
        expect_that!(now.0.year(), gt(2025));
        expect_that!(now.0.year(), lt(2050));
    }

    // Time::date

    #[gtest]
    fn test_date_first_day() {
        let now = Time::date(2025, 1, 1);
        expect_that!(now.0.year(), eq(2025));
        expect_that!(now.0.month(), eq(1));
        expect_that!(now.0.day(), eq(1));
    }

    #[gtest]
    fn test_date_last_day() {
        let now = Time::date(2025, 12, 31);
        expect_that!(now.0.year(), eq(2025));
        expect_that!(now.0.month(), eq(12));
        expect_that!(now.0.day(), eq(31));
    }

    #[gtest]
    fn test_date_leap_year() {
        let now = Time::date(2028, 02, 29);
        expect_that!(now.0.year(), eq(2028));
        expect_that!(now.0.month(), eq(02));
        expect_that!(now.0.day(), eq(29));
    }

    // Time::clock

    #[gtest]
    fn test_clock_am() {
        let now = Time::date(2028, 02, 29).clock(02, 44, 59);
        expect_that!(now.0.hour(), eq(02));
        expect_that!(now.0.minute(), eq(44));
        expect_that!(now.0.second(), eq(59));
    }

    #[gtest]
    fn test_clock_pm() {
        let now = Time::date(2024, 09, 01).clock(18, 02, 00);
        expect_that!(now.0.hour(), eq(18));
        expect_that!(now.0.minute(), eq(02));
        expect_that!(now.0.second(), eq(00));
    }

    // Time::parse_date_iso

    #[gtest]
    fn test_parse_date_iso_first_day() {
        let parsed = Time::parse_date_iso("0001-01-01");
        let manual = Time::date(0001, 01, 01);
        expect_that!(parsed, eq(manual));
    }

    #[gtest]
    fn test_parse_date_iso_last_day() {
        let parsed = Time::parse_date_iso("2026-12-31");
        let manual = Time::date(2026, 12, 31);
        expect_that!(parsed, eq(manual));
    }

    // Time::parse_datetime_iso

    #[gtest]
    fn test_parse_datetime_iso() {
        let parsed = Time::parse_datetime_iso("2026-02-19T23:15:00Z").unwrap();
        let manual = Time::date(2026, 02, 20).clock(00, 15, 00); // Compares with local time
        expect_that!(parsed, eq(manual));
    }

    // Time::start_of_day

    #[gtest]
    fn test_start_of_day() {
        let time = Time::date(2024, 05, 04).clock(01, 14, 59);
        let start = Time::date(2024, 05, 04).clock(00, 00, 00);
        expect_that!(time.start_of_day(), eq(start))
    }

    #[gtest]
    fn test_start_of_day_no_change() {
        let time = Time::date(2024, 05, 04).clock(00, 00, 00);
        let start = Time::date(2024, 05, 04).clock(00, 00, 00);
        expect_that!(time.start_of_day(), eq(start))
    }

    #[gtest]
    fn test_start_of_day_last_second() {
        let time = Time::date(2024, 05, 04).clock(23, 59, 59);
        let start = Time::date(2024, 05, 04).clock(00, 00, 00);
        expect_that!(time.start_of_day(), eq(start))
    }

    // Time::plus

    #[gtest]
    fn test_time_plus_duration() {
        let base = Time::date(2024, 06, 03).clock(20, 00, 00);
        let dur = DURATION_HOUR * 6;
        expect_that!(
            base.plus(dur),
            eq(Time::date(2024, 06, 04).clock(02, 00, 00))
        )
    }

    // Time::format_date_iso

    #[gtest]
    fn test_format_date_iso() {
        expect_that!(Time::date(2026, 10, 11).format_date_iso(), eq("2026-10-11"));
    }

    #[gtest]
    fn test_format_date_iso_single_digit() {
        expect_that!(Time::date(10, 3, 4).format_date_iso(), eq("0010-03-04"));
        expect_that!(Time::date(2037, 11, 1).format_date_iso(), eq("2037-11-01"));
        expect_that!(Time::date(2037, 8, 16).format_date_iso(), eq("2037-08-16"));
    }

    // Time::format

    #[gtest]
    fn test_format_single_digit() {
        expect_that!(
            Time::date(2037, 1, 1).clock(1, 5, 9).format("%Y%m%d%H%M%S"),
            eq("20370101010509")
        )
    }

    #[gtest]
    fn test_format_double_digit() {
        expect_that!(
            Time::date(2037, 11, 22)
                .clock(21, 54, 11)
                .format("%Y-%m/%d %H %M"),
            eq("2037-11/22 21 54")
        )
    }

    // Time::format_utc

    #[gtest]
    fn test_format_utc() {
        expect_that!(
            Time::date(2037, 11, 22)
                .clock(21, 54, 11)
                .format_utc("%Y-%m-%d %H-%M"),
            eq("2037-11-22 20-54")
        )
    }

    // Time::get_hour

    #[gtest]
    fn test_get_hour_first() {
        expect_that!(
            Time::date(2026, 01, 02).clock(00, 00, 01).get_hour(),
            eq(00)
        );
    }

    #[gtest]
    fn test_get_hour_last() {
        expect_that!(
            Time::date(2026, 11, 22).clock(23, 59, 59).get_hour(),
            eq(23)
        );
    }

    // Time::is_weekend

    #[gtest]
    fn test_is_weekend_weekend() {
        expect_that!(Time::date(2026, 02, 07).is_weekend(), is_true()); // Saturday
        expect_that!(Time::date(2026, 02, 08).is_weekend(), is_true()); // Sunday
    }

    #[gtest]
    fn test_is_weekend_not_weekend() {
        expect_that!(Time::date(2026, 02, 09).is_weekend(), is_false()); // Monday
        expect_that!(Time::date(2026, 02, 10).is_weekend(), is_false()); // Tuesday
        expect_that!(Time::date(2026, 02, 11).is_weekend(), is_false()); // Wednesday
        expect_that!(Time::date(2026, 02, 12).is_weekend(), is_false()); // Thursday
        expect_that!(Time::date(2026, 02, 13).is_weekend(), is_false()); // Friday (not 4-day work week)
    }

    // Time::hours_between

    #[gtest]
    fn test_hours_between_same_hour() {
        let hour1 = Time::date(2024, 5, 4).clock(5, 33, 2);
        let hour2 = Time::date(2024, 5, 4).clock(5, 59, 59);
        let between = hour1.hours_between(&hour2);

        assert_that!(between.len(), eq(1));
        expect_that!(
            between.get(0).unwrap(),
            eq(&Time::date(2024, 5, 4).clock(5, 0, 0))
        )
    }

    #[gtest]
    fn test_hours_between_three_hours() {
        let hour1 = Time::date(2024, 5, 4).clock(5, 33, 2);
        let hour2 = Time::date(2024, 5, 4).clock(7, 59, 59);
        let between = hour1.hours_between(&hour2);

        assert_that!(between.len(), eq(3));
        expect_that!(
            between.get(0).unwrap(),
            eq(&Time::date(2024, 5, 4).clock(5, 0, 0))
        );
        expect_that!(
            between.get(1).unwrap(),
            eq(&Time::date(2024, 5, 4).clock(6, 0, 0))
        );
        expect_that!(
            between.get(2).unwrap(),
            eq(&Time::date(2024, 5, 4).clock(7, 0, 0))
        )
    }

    #[gtest]
    fn test_hours_between_barely_start_of_hour() {
        let hour1 = Time::date(2024, 5, 4).clock(5, 33, 2);
        let hour2 = Time::date(2024, 5, 4).clock(6, 0, 0);
        let between = hour1.hours_between(&hour2);

        assert_that!(between.len(), eq(1));
        expect_that!(
            between.get(0).unwrap(),
            eq(&Time::date(2024, 5, 4).clock(5, 0, 0))
        );
    }

    // Time::diff

    #[gtest]
    fn test_diff_min_max() {
        expect_that!(
            Time::date(2026, 02, 18)
                .clock(16, 12, 55)
                .diff(&Time::date(2026, 02, 18).clock(20, 12, 57)),
            eq(DURATION_HOUR * 4 + DURATION_1SEC * 2)
        );
    }

    #[gtest]
    fn test_diff_max_min() {
        expect_that!(
            Time::date(2026, 02, 18)
                .clock(20, 12, 57)
                .diff(&Time::date(2026, 02, 18).clock(16, 12, 55)),
            eq(DURATION_HOUR * 4 + DURATION_1SEC * 2)
        );
    }

    #[gtest]
    fn test_diff_cross_day() {
        expect_that!(
            Time::date(2026, 02, 18)
                .clock(16, 16, 57)
                .diff(&Time::date(2026, 03, 02).clock(16, 16, 57)),
            eq(DURATION_24HOUR * 12)
        );
    }

    #[gtest]
    fn test_diff_same() {
        expect_that!(
            Time::date(2026, 02, 18)
                .clock(16, 16, 57)
                .diff(&Time::date(2026, 02, 18).clock(16, 16, 57)),
            eq(DURATION_HOUR * 0)
        );
    }
}
