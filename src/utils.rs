use chrono::{DateTime, Days, Duration, Local, Timelike, Utc};

pub fn datetime_to_yyyy_mm_dd(date: DateTime<Utc>) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub fn start_of_hour(date: &DateTime<Utc>) -> DateTime<Utc> {
    date.with_minute(0).unwrap().with_second(0).unwrap()
}

pub fn start_of_day(date: &DateTime<Utc>) -> DateTime<Utc> {
    start_of_hour(date).with_hour(0).unwrap()
}

pub fn get_dates() -> (DateTime<Utc>, DateTime<Utc>) {
    let now = start_of_day(&Utc::now());

    (now, now.checked_add_days(Days::new(1)).unwrap())
}

/// Finds the DateTime hours between two DateTimes.
/// If the DateTimes are both in the same hour, only one hour will be returned.
/// If the end date time is at 00:00, it will not include that hour (it assumes it is the end of the previous hour).
/// The code assumes `start` is before `end`.
pub fn hours_between(start: &DateTime<Utc>, end: &DateTime<Utc>) -> Vec<DateTime<Utc>> {
    let mut hours = Vec::new();

    // Round down to the start of the hour
    let mut current = start_of_hour(start);

    // If `end` is exactly on the hour, treat it as exclusive
    let adjusted_end = if end.minute() == 0 && end.second() == 0 {
        *end - Duration::hours(1)
    } else {
        *end
    };

    while current <= adjusted_end {
        hours.push(current);
        current += Duration::hours(1);
    }

    hours
}

// TODO: Testing
pub fn utc_to_local(utc_time: &DateTime<Utc>) -> DateTime<Local> {
    DateTime::<Local>::from(*utc_time)
}

pub fn round_to_decimals(float: f64, decimals: i32) -> f64 {
    let power = 10f64.powi(decimals);
    (float * power).round() / power
}

pub fn average_f64_vec(input: Vec<f64>) -> f64 {
    input.iter().sum::<f64>() / input.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Datelike, TimeZone};
    use googletest::prelude::*;

    #[gtest]
    fn test_yyyy_mm_dd() {
        expect_that!(
            datetime_to_yyyy_mm_dd(Utc.with_ymd_and_hms(2024, 10, 25, 21, 58, 11).unwrap()),
            eq("2024-10-25")
        );
    }

    #[gtest]
    fn test_yyyy_mm_dd_single_digit() {
        expect_that!(
            datetime_to_yyyy_mm_dd(Utc.with_ymd_and_hms(10, 2, 3, 0, 0, 0).unwrap()),
            eq("0010-02-03")
        );

        expect_that!(
            datetime_to_yyyy_mm_dd(Utc.with_ymd_and_hms(2037, 11, 1, 23, 59, 59).unwrap()),
            eq("2037-11-01")
        );
    }

    #[gtest]
    fn test_start_of_hour() {
        expect_that!(
            start_of_hour(&Utc.with_ymd_and_hms(2024, 5, 4, 2, 14, 59).unwrap()),
            eq(Utc.with_ymd_and_hms(2024, 5, 4, 2, 0, 0).unwrap())
        )
    }

    #[gtest]
    fn test_start_of_hour_no_change() {
        expect_that!(
            start_of_hour(&Utc.with_ymd_and_hms(2027, 12, 24, 22, 0, 0).unwrap()),
            eq(Utc.with_ymd_and_hms(2027, 12, 24, 22, 0, 0).unwrap())
        )
    }

    #[gtest]
    fn test_start_of_day() {
        expect_that!(
            start_of_day(&Utc.with_ymd_and_hms(2024, 5, 4, 2, 14, 59).unwrap()),
            eq(Utc.with_ymd_and_hms(2024, 5, 4, 0, 0, 0).unwrap())
        )
    }

    #[gtest]
    fn test_start_of_day_no_change() {
        expect_that!(
            start_of_day(&Utc.with_ymd_and_hms(2024, 12, 24, 0, 0, 0).unwrap()),
            eq(Utc.with_ymd_and_hms(2024, 12, 24, 0, 0, 0).unwrap())
        )
    }

    // TODO: Emulate now time for repeatable tests
    #[gtest]
    fn test_get_dates() {
        let dates = get_dates();
        let now = Utc::now();

        expect_that!(now.day(), eq(dates.0.day()));
        expect_that!(now.day() + 1, eq(dates.1.day()))
    }

    #[gtest]
    fn test_hours_between_same_hour() {
        let hour1 = Utc.with_ymd_and_hms(2024, 5, 4, 5, 33, 2).unwrap();
        let hour2 = Utc.with_ymd_and_hms(2024, 5, 4, 5, 59, 59).unwrap();
        let hours = hours_between(&hour1, &hour2);

        assert_that!(hours.len(), eq(1));
        expect_that!(
            *hours.get(0).unwrap(),
            eq(Utc.with_ymd_and_hms(2024, 5, 4, 5, 0, 0).unwrap())
        )
    }

    #[gtest]
    fn test_hours_between_three_hours() {
        let hour1 = Utc.with_ymd_and_hms(2024, 5, 4, 5, 33, 2).unwrap();
        let hour2 = Utc.with_ymd_and_hms(2024, 5, 4, 7, 59, 59).unwrap();
        let hours = hours_between(&hour1, &hour2);

        assert_that!(hours.len(), eq(3));
        expect_that!(
            *hours.get(0).unwrap(),
            eq(Utc.with_ymd_and_hms(2024, 5, 4, 5, 0, 0).unwrap())
        );
        expect_that!(
            *hours.get(1).unwrap(),
            eq(Utc.with_ymd_and_hms(2024, 5, 4, 6, 0, 0).unwrap())
        );
        expect_that!(
            *hours.get(2).unwrap(),
            eq(Utc.with_ymd_and_hms(2024, 5, 4, 7, 0, 0).unwrap())
        )
    }

    #[gtest]
    fn test_hours_between_barely_start_of_hour() {
        let hour1 = Utc.with_ymd_and_hms(2024, 5, 4, 5, 33, 2).unwrap();
        let hour2 = Utc.with_ymd_and_hms(2024, 5, 4, 6, 0, 0).unwrap();
        let hours = hours_between(&hour1, &hour2);

        assert_that!(hours.len(), eq(1));
        expect_that!(
            *hours.get(0).unwrap(),
            eq(Utc.with_ymd_and_hms(2024, 5, 4, 5, 0, 0).unwrap())
        );
    }

    #[gtest]
    fn test_round_to_decimals() {
        expect_that!(round_to_decimals(10.0, 2), eq(10.0));
        expect_that!(round_to_decimals(12.2, 12), eq(12.2));
        expect_that!(round_to_decimals(12.0005, 3), eq(12.001));
        expect_that!(round_to_decimals(-2.0, 0), eq(-2.0));
        expect_that!(round_to_decimals(-2.49, 0), eq(-2.0));
        expect_that!(round_to_decimals(-2.5, 0), eq(-3.0));
    }

    #[gtest]
    fn test_average_f64_vec_whole() {
        expect_that!(average_f64_vec(vec![10.0, 20.0]), eq(15.0));
        expect_that!(average_f64_vec(vec![-100.0, 20.0]), eq(-40.0));
        expect_that!(average_f64_vec(vec![1.0, 2.0, 3.0, 4.0, 5.0]), eq(3.0));
    }

    #[gtest]
    fn test_average_f64_vec_decimal() {
        expect_that!(average_f64_vec(vec![10.2, 10.25]), eq(10.225));
        expect_that!(average_f64_vec(vec![-100.5, 20.5]), eq(-40.0));
    }
}
