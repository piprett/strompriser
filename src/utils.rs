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
    use chrono::{Datelike, TimeZone};

    #[test]
    fn test_yyyy_mm_dd() {
        assert_eq!(
            datetime_to_yyyy_mm_dd(Utc.with_ymd_and_hms(2024, 10, 25, 21, 58, 11).unwrap()),
            "2024-10-25"
        );
    }

    #[test]
    fn test_get_dates() {
        let dates = get_dates();
        let now = Utc::now();

        assert_eq!(now.day(), dates.0.day());
        assert_eq!(now.day() + 1, dates.1.day())
    }

    #[test]
    fn test_round_to_decimals() {
        assert_eq!(round_to_decimals(10.0, 2), 10.0);
        assert_eq!(round_to_decimals(12.2, 12), 12.2);
        assert_eq!(round_to_decimals(12.0005, 3), 12.001);
    }
}
