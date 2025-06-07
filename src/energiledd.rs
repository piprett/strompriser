use chrono::{DateTime, Datelike, Local, Timelike};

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

    pub fn from_datetime(time: DateTime<Local>) -> Self {
        match time.weekday() {
            chrono::Weekday::Sat | chrono::Weekday::Sun => Energiledd::Natt,
            _ => {
                if time.hour() >= 6 && time.hour() < 22 {
                    Energiledd::Dag
                } else {
                    Energiledd::Natt
                }
            }
        }
    }
}
