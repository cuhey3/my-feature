use crate::games::connect4_feature::board::Connect4Stone;
pub use crate::games::connect4_feature::drawable_data::Connect4DrawableData;
use my_feature_core::Order;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput};

mod board;
pub mod cpu_if_impl;
mod drawable_data;

enum Connect4Phase {
    Ready,
    PlayerAInput,
    PlayerBInput,
    Result,
}

pub struct Connect4Feature {
    connect4_phase: Connect4Phase,
    feature_id: Option<FeatureId>,
    drawable_data: Connect4DrawableData,
}

impl Connect4Feature {
    pub fn new() -> Connect4Feature {
        Connect4Feature {
            connect4_phase: Connect4Phase::Ready,
            drawable_data: Connect4DrawableData::new(),
            feature_id: None,
        }
    }
}

impl Connect4Feature {
    fn get_drawable_data(&self) -> Connect4DrawableData {
        self.drawable_data.clone()
    }

    fn common_input_logic(&mut self, input: &FeatureInput, is_player_a: bool) {
        if self
            .drawable_data
            .get_mut_board()
            .checked_place_stone(input)
        {
            if self.drawable_data.get_board().get_winner().is_some() {
                self.connect4_phase = Connect4Phase::Result;
            } else {
                self.connect4_phase = if is_player_a {
                    Connect4Phase::PlayerBInput
                } else {
                    Connect4Phase::PlayerAInput
                };
            }
        }
    }

    fn create_stone_input_label_values() -> Vec<(String, String)> {
        (1..=7)
            .map(|n| format!("{}", n))
            .map(|n| (n.to_owned(), n))
            .collect::<Vec<_>>()
    }

    pub fn get_signature_static() -> &'static str {
        "Connect4Feature"
    }
}

impl Feature for Connect4Feature {
    fn get_orders(&mut self) -> (Vec<Order>, bool) {
        match self.connect4_phase {
            Connect4Phase::Ready => {
                self.connect4_phase = Connect4Phase::PlayerAInput;
                (
                    vec![
                        Order::create_feature_id(self.get_signature()),
                        Order::message("ゲームを開始しました".to_owned()),
                    ],
                    true,
                )
            }
            Connect4Phase::PlayerAInput => (
                vec![
                    Order::draw(self.feature_id, Box::new(self.get_drawable_data())),
                    Order::input(
                        0,
                        Some("先手の番です".to_owned()),
                        Some(Connect4Feature::create_stone_input_label_values()),
                        None,
                    ),
                ],
                true,
            ),
            Connect4Phase::PlayerBInput => (
                vec![
                    Order::draw(self.feature_id, Box::new(self.get_drawable_data())),
                    Order::input(
                        1,
                        Some("後手の番です".to_owned()),
                        Some(Connect4Feature::create_stone_input_label_values()),
                        None,
                    ),
                ],
                true,
            ),
            Connect4Phase::Result => {
                if let Some(stone) = &self.drawable_data.get_board().get_winner() {
                    let winner_str = match stone {
                        Connect4Stone::None => {
                            panic!()
                        }
                        Connect4Stone::Black => "先手",
                        Connect4Stone::White => "後手",
                    };
                    (
                        vec![
                            Order::draw(self.feature_id, Box::new(self.get_drawable_data())),
                            Order::message(format!("{}の勝ちです", winner_str)),
                        ],
                        false,
                    )
                } else {
                    panic!()
                }
            }
        }
    }

    fn input(&mut self, input: &FeatureInput) {
        match self.connect4_phase {
            Connect4Phase::PlayerAInput => {
                self.common_input_logic(input, true);
            }
            Connect4Phase::PlayerBInput => {
                self.common_input_logic(input, false);
            }
            Connect4Phase::Result | Connect4Phase::Ready => panic!(),
        }
    }

    fn set_feature_id(&mut self, signature: &'static str, feature_id: FeatureId) {
        if signature == "Connect4Feature" {
            self.feature_id = Some(feature_id);
        }
    }

    fn get_feature_id(&self) -> Option<FeatureId> {
        self.feature_id
    }

    fn get_signature(&self) -> String {
        Self::get_signature_static().to_owned()
    }
}

impl Default for Connect4Feature {
    fn default() -> Connect4Feature {
        Self::new()
    }
}
