use my_feature_core::drawer::InputDrawableData;
use my_feature_core::feature::FeatureInput;
use my_feature_core::feature::{Feature, FeatureId};
use my_feature_core::{Language, OperatorType, Order};

enum GameOperatorSettingMessage {
    HowManyPlayers,
    PlayOnline,
    WhoOperate,
    SearchOpponent,
}
enum GameOperatorSettingPhase {
    Ready,
    NetworkModeInput,
    OperatorTypeInput,
    RequireOperator,
    Fill,
    GameEnd,
}

pub struct GameOperatorSettingFeature {
    player_number: usize,
    has_network: bool,
    // TODO
    // ちゃんと group_id と一緒に管理する
    created_operator_number: usize,
    operator_types: Vec<OperatorType>,
    phase: GameOperatorSettingPhase,
    feature: Option<Box<dyn Feature>>,
    language: Language,
}

impl GameOperatorSettingFeature {
    pub fn new(player_number: usize, language: Option<Language>) -> GameOperatorSettingFeature {
        let language = language.as_ref().unwrap_or(&Language::EN).to_owned();
        GameOperatorSettingFeature {
            player_number,
            has_network: false,
            created_operator_number: 0,
            operator_types: vec![],
            phase: GameOperatorSettingPhase::Ready,
            feature: None,
            language,
        }
    }

    pub fn set_feature(&mut self, feature: Box<dyn Feature>) {
        self.feature = Some(feature);
    }

    fn translate(&self, message: GameOperatorSettingMessage) -> String {
        match self.language {
            Language::JA => match message {
                GameOperatorSettingMessage::HowManyPlayers => {
                    return format!("このゲームは{}人用です。", self.player_number);
                }

                GameOperatorSettingMessage::PlayOnline => "ネット対戦しますか？",
                GameOperatorSettingMessage::WhoOperate => {
                    return format!(
                        "プレイヤー{}は誰が操作しますか？",
                        self.created_operator_number + 1
                    );
                }
                GameOperatorSettingMessage::SearchOpponent => "対戦相手を探しています…",
            },
            Language::EN => match message {
                GameOperatorSettingMessage::HowManyPlayers => {
                    return format!("this game is for {} players.", self.player_number);
                }
                GameOperatorSettingMessage::PlayOnline => "do you want to play online?",
                GameOperatorSettingMessage::WhoOperate => {
                    return format!(
                        "who will control player {}?",
                        self.created_operator_number + 1
                    );
                }
                GameOperatorSettingMessage::SearchOpponent => "searching for an opponent...",
            },
        }
        .to_owned()
    }

    fn input_to_operator_input(&mut self, orders: Vec<Order>) -> Vec<Order> {
        orders
            .into_iter()
            .map(|order| match order {
                Order::Input(index, drawable_data, time_out_setting) => Order::operator_input(
                    "connect4".to_owned(),
                    index,
                    drawable_data,
                    time_out_setting,
                ),
                _ => order,
            })
            .collect::<Vec<Order>>()
    }

    pub fn get_signature_static() -> &'static str {
        "GameOperatorSettingFeature"
    }
}

impl Feature for GameOperatorSettingFeature {
    fn get_orders(&mut self) -> (Vec<Order>, bool) {
        match self.phase {
            GameOperatorSettingPhase::Ready => {
                if self.player_number > 1 {
                    self.phase = GameOperatorSettingPhase::NetworkModeInput;
                } else {
                    self.phase = GameOperatorSettingPhase::OperatorTypeInput;
                }
                (
                    vec![Order::message(
                        self.translate(GameOperatorSettingMessage::HowManyPlayers),
                    )],
                    true,
                )
            }
            GameOperatorSettingPhase::NetworkModeInput => (
                vec![Order::input(
                    0,
                    Some(self.translate(GameOperatorSettingMessage::PlayOnline)),
                    Some(InputDrawableData::yes_no_value_labels(&self.language)),
                    None,
                )],
                true,
            ),
            GameOperatorSettingPhase::OperatorTypeInput => (
                vec![Order::input(
                    0,
                    Some(self.translate(GameOperatorSettingMessage::WhoOperate)),
                    Some(vec![
                        (
                            if matches!(self.language, Language::JA) {
                                "あなた"
                            } else {
                                "You"
                            }
                            .to_owned(),
                            "y".to_owned(),
                        ),
                        ("CPU".to_owned(), "c".to_owned()),
                    ]),
                    None,
                )],
                true,
            ),

            GameOperatorSettingPhase::RequireOperator => {
                // TODO
                // ちゃんとやる
                match self.operator_types.get(self.created_operator_number) {
                    None => {
                        panic!()
                    }
                    Some(operator_type) => {
                        let mut orders = vec![Order::operator(
                            "connect4".to_owned(),
                            operator_type.clone(),
                        )];
                        if let OperatorType::Network = operator_type {
                            orders.insert(
                                0,
                                Order::message(
                                    self.translate(GameOperatorSettingMessage::SearchOpponent),
                                ),
                            );
                        }
                        (orders, true)
                    }
                }
            }
            GameOperatorSettingPhase::Fill => {
                // TODO
                // 先手後手を決定したりする

                if let Some(feature) = self.feature.as_mut() {
                    let (orders, continue_flag) = feature.get_orders();
                    let orders = self.input_to_operator_input(orders);
                    if orders.is_empty() || !continue_flag {
                        self.phase = GameOperatorSettingPhase::GameEnd;
                        return if orders.is_empty() {
                            self.get_orders()
                        } else {
                            // 子が false でも親に処理が戻るだけなので continue_flag をそのまま返却できない
                            (orders, true)
                        };
                    }
                    (orders, continue_flag)
                } else {
                    panic!()
                }
            }
            GameOperatorSettingPhase::GameEnd => (vec![], false),
        }
    }

    fn input(&mut self, input: &FeatureInput) {
        match self.phase {
            GameOperatorSettingPhase::Ready => panic!(),
            GameOperatorSettingPhase::NetworkModeInput => {
                if let Some(str_value) = input.get_str_value() {
                    match str_value.as_str() {
                        "y" => {
                            self.has_network = true;
                            self.operator_types.push(OperatorType::Human);
                            self.phase = GameOperatorSettingPhase::RequireOperator;
                        }
                        "n" => {
                            self.has_network = false;
                            self.phase = GameOperatorSettingPhase::OperatorTypeInput;
                        }
                        _ => (),
                    }
                }
            }
            GameOperatorSettingPhase::OperatorTypeInput => {
                if let Some(str_value) = input.get_str_value() {
                    match str_value.as_str() {
                        "y" => {
                            self.operator_types.push(OperatorType::Human);
                            self.phase = GameOperatorSettingPhase::RequireOperator;
                        }
                        "c" => {
                            self.operator_types.push(OperatorType::CPU);
                            self.phase = GameOperatorSettingPhase::RequireOperator;
                        }
                        "n" => {
                            self.operator_types.push(OperatorType::Network);
                            self.phase = GameOperatorSettingPhase::RequireOperator;
                        }
                        _ => (),
                    }
                }
            }
            GameOperatorSettingPhase::Fill => {
                if let Some(feature) = self.feature.as_mut() {
                    feature.input(input);
                }
            }
            GameOperatorSettingPhase::RequireOperator => panic!(),
            GameOperatorSettingPhase::GameEnd => panic!(),
        }
    }

    fn operator_created(&mut self, _group_id: String) {
        // TODO
        // ちゃんと group_id と一緒に管理する
        self.created_operator_number += 1;
        if self.created_operator_number >= self.player_number {
            self.phase = GameOperatorSettingPhase::Fill;
        } else {
            if self.has_network {
                self.operator_types.push(OperatorType::Network);
                self.phase = GameOperatorSettingPhase::RequireOperator;
            } else {
                self.phase = GameOperatorSettingPhase::OperatorTypeInput;
            }
        }
    }

    fn set_feature_id(&mut self, signature: &'static str, feature_id: FeatureId) {
        if let Some(feature) = self.feature.as_mut() {
            feature.set_feature_id(signature, feature_id);
        }
    }

    fn get_feature_id(&self) -> Option<FeatureId> {
        todo!()
    }

    fn get_signature(&self) -> String {
        Self::get_signature_static().to_owned()
    }
}
