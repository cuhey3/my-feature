pub enum CoordinateEventType {
    KeyDown,
    KeyUp,
    Move,
}

struct CoordinateEvent {
    x: f64,
    y: f64,
    coordinate_event_type: Option<CoordinateEventType>,
}

pub struct FeatureInput {
    str_value: Option<String>,
    coordinate_event: CoordinateEvent,
    epoch_millis: u64,
}

impl FeatureInput {
    pub fn new_from_string(str: String) -> FeatureInput {
        FeatureInput {
            str_value: Some(str),
            coordinate_event: CoordinateEvent {
                x: 0.0,
                y: 0.0,
                coordinate_event_type: None,
            },
            epoch_millis: 0,
        }
    }

    pub fn get_str_value(&self) -> &Option<String> {
        &self.str_value
    }
}
