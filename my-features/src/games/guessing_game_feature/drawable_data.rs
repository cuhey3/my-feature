use crate::games::guessing_game_feature::GuessingGameMessage;
use my_feature_core::Language;
use my_feature_core::drawer::DrawableData;
use std::any::Any;

#[derive(Clone)]
pub struct GuessingGameDrawableData {
    possible_largest_number: usize,
    possible_smallest_number: usize,
    input_count: usize,
    language: Language,
}

impl GuessingGameDrawableData {
    pub fn new(language: Language) -> GuessingGameDrawableData {
        GuessingGameDrawableData {
            possible_largest_number: 100,
            possible_smallest_number: 1,
            input_count: 0,
            language,
        }
    }

    pub fn set_possible_largest_number(&mut self, value: usize) {
        self.possible_largest_number = value;
    }

    pub fn set_possible_smallest_number(&mut self, value: usize) {
        self.possible_smallest_number = value;
    }

    pub fn increment_input_count(&mut self) {
        self.input_count += 1;
    }

    pub fn get_possible_largest_number(&self) -> usize {
        self.possible_largest_number
    }

    pub fn get_possible_smallest_number(&self) -> usize {
        self.possible_smallest_number
    }

    pub fn translate(&self, guessing_game_message: GuessingGameMessage) -> String {
        match self.language {
            Language::JA => match guessing_game_message {
                GuessingGameMessage::Start => "ゲームを開始しました。".to_owned(),
                GuessingGameMessage::InputNumber => "1から100までを入力...".to_owned(),
                GuessingGameMessage::Correct => "正解です".to_owned(),
                GuessingGameMessage::TooLarge => "大きすぎる！".to_owned(),
                GuessingGameMessage::TooSmall => "小さすぎる！".to_owned(),
                GuessingGameMessage::Result => {
                    format!("当てるまでに {}回かかりました", self.input_count)
                }
            },
            Language::EN => match guessing_game_message {
                GuessingGameMessage::Start => "start guessing game.".to_owned(),
                GuessingGameMessage::InputNumber => "input number from 1 to 100".to_owned(),
                GuessingGameMessage::Correct => "correct".to_owned(),
                GuessingGameMessage::TooLarge => "too large!".to_owned(),
                GuessingGameMessage::TooSmall => "too small!".to_owned(),
                GuessingGameMessage::Result => {
                    format!("correct answer in {} tries.", self.input_count)
                }
            },
        }
    }
}

impl DrawableData for GuessingGameDrawableData {
    fn get_signature(&self) -> String {
        "GuessingGameDrawableData".to_string()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
