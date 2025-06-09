use chrono::{DateTime, Datelike, Local, Timelike, Utc};

pub enum Energiledd {
    Dag,
    Natt,
}

impl Energiledd {
    pub fn get_price(self) -> f64 {
        match self {
            Energiledd::Dag => 0.5755,
            Energiledd::Natt => 0.4255,
        }
    }

    pub fn from_datetime(datetime_utc: DateTime<Utc>) -> Self {
        // Convert from UTC to local since energiledd is based on local time
        let datetime = DateTime::<Local>::from(datetime_utc);

        match datetime.weekday() {
            chrono::Weekday::Sat | chrono::Weekday::Sun => Energiledd::Natt,
            _ => {
                if datetime.hour() >= 6 && datetime.hour() < 22 {
                    Energiledd::Dag
                } else {
                    Energiledd::Natt
                }
            }
        }
    }
}

