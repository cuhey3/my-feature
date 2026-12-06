pub mod drawable_data;

pub use crate::games::gcp_feature::drawable_data::GCPDrawableData;
use crate::games::gcp_feature::drawable_data::GCPMessage;
use my_feature_core::drawer::InputDrawableData;
use my_feature_core::feature::FeatureInput;
use my_feature_core::feature::{Feature, FeatureId};
use my_feature_core::{Language, Order, TimeOutSetting};
use rand;
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use std::time::Duration;

enum GCPPhase {
    Ready,
    OneGameInput,
    TimeOut,
    OneGameResult,
    ContinueInput,
    EndGame,
}

pub struct GCPFeature {
    gcp_phase: GCPPhase,
    player_recent_hand_str: String,
    rng: SmallRng,
    drawable_data: GCPDrawableData,
    feature_id: Option<FeatureId>,
}

impl GCPFeature {
    pub fn new(language: Option<Language>, seed: u64) -> GCPFeature {
        let language_unwrapped = language.as_ref().unwrap_or(&Language::EN);
        GCPFeature {
            gcp_phase: GCPPhase::Ready,
            player_recent_hand_str: "".to_string(),
            rng: SmallRng::seed_from_u64(seed),
            drawable_data: GCPDrawableData::new(language_unwrapped.to_owned()),
            feature_id: None,
        }
    }

    fn get_drawable_data(&self) -> GCPDrawableData {
        self.drawable_data.clone()
    }

    fn create_input_order(&self) -> Order {
        let input_duration = Duration::from_secs(3);
        let mut value_labels = vec![
            (
                self.drawable_data.translate(GCPMessage::RockLabel),
                self.drawable_data.translate(GCPMessage::RockValue),
            ),
            (
                self.drawable_data.translate(GCPMessage::PaperLabel),
                self.drawable_data.translate(GCPMessage::PaperValue),
            ),
            (
                self.drawable_data.translate(GCPMessage::ScissorsLabel),
                self.drawable_data.translate(GCPMessage::ScissorsValue),
            ),
        ];
        if matches!(self.drawable_data.get_language(), Language::JA) {
            value_labels.swap(1, 2);
        }
        Order::input(
            0,
            Some(self.drawable_data.translate(GCPMessage::InputHand)),
            Some(value_labels),
            Some(TimeOutSetting::new(input_duration)),
        )
    }

    pub fn get_signature_static() -> &'static str {
        "GCPFeature"
    }
}

impl Feature for GCPFeature {
    fn get_orders(&mut self) -> (Vec<Order>, bool) {
        match self.gcp_phase {
            GCPPhase::Ready => {
                self.gcp_phase = GCPPhase::OneGameInput;
                (
                    vec![
                        Order::create_feature_id(self.get_signature()),
                        Order::message(self.drawable_data.translate(GCPMessage::Start)),
                    ],
                    true,
                )
            }
            GCPPhase::OneGameInput => {
                let mut orders = vec![
                    Order::draw(self.feature_id, Box::new(self.get_drawable_data())),
                    self.create_input_order(),
                ];
                if !self.drawable_data.player_is_recent_winner().is_some()
                    && !self.player_recent_hand_str.is_empty()
                {
                    self.player_recent_hand_str = "".to_owned();
                    orders.insert(
                        0,
                        Order::message(self.drawable_data.translate(GCPMessage::Tie)),
                    );
                }
                (orders, true)
            }
            GCPPhase::TimeOut => {
                self.gcp_phase = GCPPhase::OneGameInput;
                (
                    vec![Order::message(
                        self.drawable_data.translate(GCPMessage::TimeOut),
                    )],
                    true,
                )
            }
            GCPPhase::OneGameResult => {
                self.gcp_phase = GCPPhase::ContinueInput;
                (
                    vec![Order::message(
                        self.drawable_data.translate(GCPMessage::OneGameResult),
                    )],
                    true,
                )
            }
            GCPPhase::ContinueInput => (
                vec![Order::input(
                    0,
                    Some(self.drawable_data.translate(GCPMessage::ContinueInput)),
                    Some(InputDrawableData::yes_no_value_labels(
                        self.drawable_data.get_language(),
                    )),
                    None,
                )],
                true,
            ),
            GCPPhase::EndGame => (
                vec![Order::message(
                    self.drawable_data.translate(GCPMessage::EndGame),
                )],
                false,
            ),
        }
    }

    fn input(&mut self, input: &FeatureInput) {
        match self.gcp_phase {
            GCPPhase::Ready => self.gcp_phase = GCPPhase::OneGameInput,
            GCPPhase::OneGameInput => {
                let mut player_gcp = 0;
                if let Some(str_value) = &input.get_str_value() {
                    match self.drawable_data.get_language() {
                        Language::EN => match str_value.as_str() {
                            "r" => {}
                            "s" => player_gcp = 1,
                            "p" => player_gcp = 2,
                            _ => return,
                        },
                        Language::JA => match str_value.as_str() {
                            "g" => {}
                            "c" => player_gcp = 1,
                            "p" => player_gcp = 2,
                            _ => return,
                        },
                    }

                    self.player_recent_hand_str = str_value.to_owned();
                }
                let r = self.rng.random_range(0.0..3.0);
                let (hand_str, player_is_recent_winner) = match r {
                    r if r < 1.0 => (
                        // 相手はグー
                        GCPMessage::RockLabel,
                        if player_gcp == 0 {
                            None
                        } else if player_gcp == 1 {
                            Some(false)
                        } else {
                            Some(true)
                        },
                    ),
                    r if r < 2.0 => (
                        // 相手はチョキ
                        GCPMessage::ScissorsLabel,
                        if player_gcp == 0 {
                            Some(true)
                        } else if player_gcp == 1 {
                            None
                        } else {
                            Some(false)
                        },
                    ),
                    _ => (
                        // 相手はパー
                        GCPMessage::PaperLabel,
                        if player_gcp == 0 {
                            Some(false)
                        } else if player_gcp == 1 {
                            Some(true)
                        } else {
                            None
                        },
                    ),
                };
                self.drawable_data
                    .set_cpu_recent_hand_str(self.drawable_data.translate(hand_str));
                match player_is_recent_winner {
                    Some(true) => {
                        self.gcp_phase = GCPPhase::OneGameResult;
                        self.drawable_data.increment_win_count();
                    }
                    Some(false) => {
                        self.gcp_phase = GCPPhase::OneGameResult;
                        self.drawable_data.increment_lose_count();
                    }
                    None => {}
                }
                self.drawable_data
                    .set_player_is_recent_winner(player_is_recent_winner);
            }
            GCPPhase::TimeOut => panic!(),
            GCPPhase::OneGameResult => self.gcp_phase = GCPPhase::ContinueInput,
            GCPPhase::ContinueInput => {
                if let Some(str_value) = &input.get_str_value() {
                    match str_value.as_str() {
                        "y" => {
                            self.gcp_phase = GCPPhase::OneGameInput;
                        }
                        "n" => self.gcp_phase = GCPPhase::EndGame,
                        _ => (),
                    }
                }
            }
            GCPPhase::EndGame => panic!(),
        }
    }

    fn timeout(&mut self) {
        match self.gcp_phase {
            GCPPhase::OneGameInput => {
                self.gcp_phase = GCPPhase::TimeOut;
            }
            _ => panic!(),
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
