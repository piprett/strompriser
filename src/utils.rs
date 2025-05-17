use chrono::{DateTime, Days, Utc};

pub fn datetime_to_yyyy_mm_dd(date: DateTime<Utc>) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub fn get_dates() -> (DateTime<Utc>, DateTime<Utc>) {
    (
        Utc::now(),
        Utc::now().checked_add_days(Days::new(1)).unwrap(),
    )
}

pub fn round_to_decimals(float: f64, decimals: i32) -> f64 {
    let power = 10f64.powi(decimals);
    (float * power).round() / power
}

#[cfg(test)]
mod tests {
    use super::*;
	use googletest::prelude::*;
    use chrono::{Datelike, TimeZone};

    #[gtest]
    fn test_yyyy_mm_dd() {
        expect_that!(
            datetime_to_yyyy_mm_dd(Utc.with_ymd_and_hms(2024, 10, 25, 21, 58, 11).unwrap()),
            eq("2024-10-25")
        );
    }

    #[gtest]
    fn test_get_dates() {
        let dates = get_dates();
        let now = Utc::now();

        expect_that!(now.day(), eq(dates.0.day()));
        expect_that!(now.day() + 1, eq(dates.1.day()))
    }

    #[gtest]
    fn test_round_to_decimals() {
        expect_that!(round_to_decimals(10.0, 2), eq(10.0));
        expect_that!(round_to_decimals(12.2, 12), eq(12.2));
        expect_that!(round_to_decimals(12.0005, 3), eq(12.001));
        expect_that!(round_to_decimals(-2.0, 0), eq(-2.0));
    }
}
