use crate::Language;
use crate::drawer::drawable_data::DrawableData;
use std::any::Any;

pub struct InputDrawableData {
    message: Option<String>,
    label_values: Vec<(String, String)>,
}

impl InputDrawableData {
    pub fn new(
        message: Option<String>,
        label_values: Option<Vec<(String, String)>>,
    ) -> InputDrawableData {
        InputDrawableData {
            message,
            label_values: label_values.unwrap_or_default(),
        }
    }

    pub fn get_message(&self) -> &Option<String> {
        &self.message
    }

    pub fn get_label_values(&self) -> &Vec<(String, String)> {
        &self.label_values
    }

    pub fn yes_no_value_labels(language: &Language) -> Vec<(String, String)> {
        match language {
            Language::JA => vec![
                ("はい".to_owned(), "y".to_owned()),
                ("いいえ".to_owned(), "n".to_owned()),
            ],
            Language::EN => vec![
                ("Yes".to_owned(), "y".to_owned()),
                ("No".to_owned(), "n".to_owned()),
            ],
        }
    }
}

impl DrawableData for InputDrawableData {
    fn get_signature(&self) -> String {
        "InputDrawableData".to_string()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
