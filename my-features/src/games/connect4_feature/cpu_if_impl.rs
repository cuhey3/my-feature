use crate::games::connect4_feature::Connect4Feature;
use crate::games::connect4_feature::board::Connect4Stone;
use my_feature_core::feature::cpu_if::{CpuIf, GameResult};
use my_feature_core::feature::{Feature, FeatureInput};

impl CpuIf for Connect4Feature {
    fn ready_state(&mut self) {
        self.get_orders();
    }

    fn get_game_result(&self) -> Option<GameResult> {
        if let Some(winner) = self.drawable_data.get_board().get_winner() {
            return match winner {
                Connect4Stone::Black => Some(GameResult::Lose),
                Connect4Stone::White => Some(GameResult::Win),
                Connect4Stone::None => None,
            };
        }
        None
    }

    fn get_legal_move_number(&self) -> usize {
        let mut count = 0;
        for i in 0..7 {
            if self.drawable_data.get_board().get_column_height(i) != 6 {
                count += 1;
            }
        }
        count
    }

    fn input_legal_move_index(&mut self, index: usize) -> FeatureInput {
        let feature_input = self.create_input_from_legal_move_index(index);
        self.input(&feature_input);
        feature_input
    }

    fn create_input_from_legal_move_index(&mut self, index: usize) -> FeatureInput {
        let mut input_index = 0;
        let mut dec_index = index;
        for i in 0..7 {
            if self.drawable_data.get_board().get_column_height(i) == 6 {
                continue;
            } else {
                if dec_index == 0 {
                    input_index = i;
                    break;
                } else {
                    dec_index -= 1;
                }
            }
        }
        FeatureInput::new_from_string(format!("{}", input_index + 1))
    }
}
