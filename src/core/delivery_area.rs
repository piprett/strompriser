use serde::Deserialize;
use std::fmt::Display;

#[derive(Deserialize)]
pub enum DeliveryArea {
    NO1,
    NO2,
    NO3,
    NO4,
    NO5,
}

impl Display for DeliveryArea {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            DeliveryArea::NO1 => "NO1",
            DeliveryArea::NO2 => "NO2",
            DeliveryArea::NO3 => "NO3",
            DeliveryArea::NO4 => "NO4",
            DeliveryArea::NO5 => "NO5",
        })
    }
}
