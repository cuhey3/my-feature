use crate::feature::Feature;
use crate::feature::feature_input::FeatureInput;

pub enum GameResult {
    Win,
    Lose,
    Draw,
}

pub trait CpuIf: Feature {
    fn ready_state(&mut self);

    fn get_game_result(&self) -> Option<GameResult>;

    fn get_legal_move_number(&self) -> usize;

    fn input_legal_move_index(&mut self, index: usize) -> FeatureInput;

    fn create_input_from_legal_move_index(&mut self, index: usize) -> FeatureInput;
}
