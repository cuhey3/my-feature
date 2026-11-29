pub mod drawer;
pub mod feature;
pub mod operator;
pub mod order;

pub use crate::operator::{Operator, OperatorType};
pub use crate::order::Order;

use crate::feature::FeatureId;
use drawer::{DrawableData, InputDrawableData};
use std::time::Duration;

#[derive(Copy, Clone)]
pub enum Language {
    JA,
    EN,
}

pub enum ExternalOrderType {
    Input(InputDrawableData),
    OperatorInput(String, InputDrawableData, usize),
    CreateOperator(String, OperatorType),
    Draw(FeatureId, Box<dyn DrawableData>),
}

#[derive(Copy, Clone)]
pub struct TimeOutSetting {
    duration: Duration,
}

impl TimeOutSetting {
    pub fn new(duration: Duration) -> Self {
        TimeOutSetting { duration }
    }

    pub fn get_duration_as_millis(&self) -> u128 {
        self.duration.as_millis()
    }
}
