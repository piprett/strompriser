use chrono::{DateTime, Datelike, Local, Timelike, Utc};

pub enum EnergyTax {
    Day,
    Night,
}

impl EnergyTax {
    pub fn get_price(self) -> f64 {
        match self {
            EnergyTax::Day => 0.5755,
            EnergyTax::Night => 0.4255,
        }
    }

    pub fn from_datetime(datetime_utc: DateTime<Utc>) -> Self {
        // Convert from UTC to local since the energy tax is based on local time
        let datetime = DateTime::<Local>::from(datetime_utc);

        match datetime.weekday() {
            chrono::Weekday::Sat | chrono::Weekday::Sun => EnergyTax::Night,
            _ => {
                if datetime.hour() >= 6 && datetime.hour() < 22 {
                    EnergyTax::Day
                } else {
                    EnergyTax::Night
                }
            }
        }
    }
}
