pub mod connect4_feature;
pub mod game_operator_setting_feature;
pub mod gcp_feature;
pub mod guessing_game_feature;
pub mod pre_game_feature;

pub enum Games {
    GCP,
    GuessingGame,
    Connect4,
}

impl Games {
    pub fn get_player_number(&self) -> usize {
        match self {
            Games::GCP => 1,
            Games::Connect4 => 2,
            Games::GuessingGame => 1,
        }
    }
}
