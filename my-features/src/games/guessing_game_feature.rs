pub mod drawable_data;

pub use crate::games::guessing_game_feature::drawable_data::GuessingGameDrawableData;
use my_feature_core::feature::cpu_if::{CpuIf, GameResult};
use my_feature_core::feature::{Feature, FeatureId, FeatureInput};
use my_feature_core::{Language, Order};
use rand;
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use std::time::Duration;

#[derive(Debug)]
enum GuessingGamePhase {
    Ready,
    OneGameInput,
    OneGameResult,
    EndGame,
}

pub struct GuessingGameFeature {
    guessing_game_phase: GuessingGamePhase,
    secret_number: usize,
    recent_input_number: usize,
    drawable_data: GuessingGameDrawableData,
    feature_id: Option<FeatureId>,
}

pub enum GuessingGameMessage {
    Start,
    InputNumber,
    Correct,
    TooLarge,
    TooSmall,
    Result,
}

impl GuessingGameFeature {
    pub fn new(language: Option<Language>, seed: u64) -> Self {
        let language_unwrapped = language.as_ref().unwrap_or(&Language::EN);
        GuessingGameFeature {
            guessing_game_phase: GuessingGamePhase::Ready,
            secret_number: SmallRng::seed_from_u64(seed).random_range(1..=100),
            recent_input_number: 0,
            drawable_data: GuessingGameDrawableData::new(language_unwrapped.to_owned()),
            feature_id: None,
        }
    }

    pub fn get_drawable_data(&self) -> GuessingGameDrawableData {
        self.drawable_data.clone()
    }

    pub fn get_signature_static() -> &'static str {
        "GuessingGameFeature"
    }
}

impl Feature for GuessingGameFeature {
    fn get_orders(&mut self) -> (Vec<Order>, bool) {
        let _input_duration = Duration::from_secs(5);
        match self.guessing_game_phase {
            GuessingGamePhase::Ready => {
                self.guessing_game_phase = GuessingGamePhase::OneGameInput;
                (
                    vec![
                        Order::create_feature_id(self.get_signature()),
                        Order::message(self.drawable_data.translate(GuessingGameMessage::Start)),
                    ],
                    true,
                )
            }
            GuessingGamePhase::OneGameInput => (
                vec![
                    Order::draw(self.feature_id, Box::new(self.get_drawable_data())),
                    // Order::input(Some(TimeOutSetting::new(input_duration))),
                    Order::input(
                        0,
                        Some(
                            self.drawable_data
                                .translate(GuessingGameMessage::InputNumber),
                        ),
                        None,
                        None,
                    ),
                ],
                true,
            ),
            GuessingGamePhase::OneGameResult => {
                if self.recent_input_number == self.secret_number {
                    self.guessing_game_phase = GuessingGamePhase::EndGame;
                    (
                        vec![Order::message(
                            self.drawable_data.translate(GuessingGameMessage::Correct),
                        )],
                        true,
                    )
                } else if self.recent_input_number > self.secret_number {
                    self.drawable_data
                        .set_possible_largest_number(self.recent_input_number - 1);
                    self.guessing_game_phase = GuessingGamePhase::OneGameInput;
                    (
                        vec![Order::message(
                            self.drawable_data.translate(GuessingGameMessage::TooLarge),
                        )],
                        true,
                    )
                } else {
                    self.guessing_game_phase = GuessingGamePhase::OneGameInput;
                    self.drawable_data
                        .set_possible_smallest_number(self.recent_input_number + 1);
                    (
                        vec![Order::message(
                            self.drawable_data.translate(GuessingGameMessage::TooSmall),
                        )],
                        true,
                    )
                }
            }
            GuessingGamePhase::EndGame => (
                vec![Order::message(
                    self.drawable_data.translate(GuessingGameMessage::Result),
                )],
                false,
            ),
        }
    }

    fn input(&mut self, input: &FeatureInput) {
        match self.guessing_game_phase {
            GuessingGamePhase::OneGameInput => {
                if let Ok(guess) = input.get_str_value().as_ref().unwrap().parse::<usize>() {
                    if !(1..=100).contains(&guess) {
                        return;
                    }
                    self.recent_input_number = guess;
                    self.drawable_data.increment_input_count();
                    self.guessing_game_phase = GuessingGamePhase::OneGameResult;
                };
            }
            GuessingGamePhase::Ready
            | GuessingGamePhase::OneGameResult
            | GuessingGamePhase::EndGame => panic!(),
        }
    }

    fn set_feature_id(&mut self, signature: &'static str, feature_id: FeatureId) {
        if signature == self.get_signature() {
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

impl CpuIf for GuessingGameFeature {
    fn ready_state(&mut self) {
        self.guessing_game_phase = GuessingGamePhase::OneGameInput;
    }

    fn get_game_result(&self) -> Option<GameResult> {
        match self.guessing_game_phase {
            GuessingGamePhase::EndGame => Some(GameResult::Win),
            _ => None,
        }
    }

    fn get_legal_move_number(&self) -> usize {
        self.drawable_data.get_possible_largest_number()
            - self.drawable_data.get_possible_smallest_number()
            + 1
    }

    fn input_legal_move_index(&mut self, index: usize) -> FeatureInput {
        let feature_input = self.create_input_from_legal_move_index(index);
        self.input(&feature_input);
        feature_input
    }

    fn create_input_from_legal_move_index(&mut self, index: usize) -> FeatureInput {
        FeatureInput::new_from_string(format!(
            "{}",
            self.drawable_data.get_possible_smallest_number() + index
        ))
    }
}
