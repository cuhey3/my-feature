use crate::games::Games;
use crate::games::connect4_feature::Connect4Feature;
use crate::games::game_operator_setting_feature::GameOperatorSettingFeature;
use crate::games::gcp_feature::GCPFeature;
use crate::games::guessing_game_feature::GuessingGameFeature;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput};
use my_feature_core::{Language, Operator, Order};

enum PreGamePhase {
    Ready,
    ReadLanguageCache,
    ChooseLanguageInput,
    WriteLanguageCache,
    ChooseGameInput,
    GameMain,
    PreGameEnd,
}

enum PreGameMessage {
    Start,
    ChooseLanguage,
    SelectGame,
    End,
    Gcp,
    GuessingGame,
    Connect4,
    LanguageOption,
}

pub struct PreGameFeature {
    child_feature: Option<Box<dyn Feature>>,
    pre_game_phase: PreGamePhase,
    chosen_game: Option<Games>,
    language: Option<Language>,
    seed: u64,
    feature_id: Option<FeatureId>,
}

impl PreGameFeature {
    pub fn new(seed: u64) -> Self {
        PreGameFeature {
            child_feature: None,
            pre_game_phase: PreGamePhase::Ready,
            chosen_game: None,
            language: None,
            seed,
            feature_id: None,
        }
    }

    fn translate(&self, pre_game_message: PreGameMessage) -> String {
        match self.language.as_ref().unwrap_or(&Language::EN) {
            Language::JA => match pre_game_message {
                PreGameMessage::Start => "プリゲームを開始します".to_owned(),
                PreGameMessage::ChooseLanguage => "言語を選択してください。".to_owned(),

                PreGameMessage::SelectGame => {
                    "ゲームまたはオプションを選択してください。".to_owned()
                }
                PreGameMessage::End => "プリゲームを終了します".to_owned(),
                PreGameMessage::Gcp => "じゃんけん".to_owned(),
                PreGameMessage::GuessingGame => "数当てゲーム".to_owned(),
                PreGameMessage::Connect4 => "コネクトフォー".to_owned(),
                PreGameMessage::LanguageOption => "言語選択".to_owned(),
            },
            Language::EN => match pre_game_message {
                PreGameMessage::Start => "start pregame...".to_owned(),
                PreGameMessage::ChooseLanguage => "choose language. ".to_owned(),
                PreGameMessage::SelectGame => "choose game or option.".to_owned(),
                PreGameMessage::End => "end pregame...".to_owned(),
                PreGameMessage::Gcp => "gcp".to_owned(),
                PreGameMessage::GuessingGame => "guessing".to_owned(),
                PreGameMessage::Connect4 => "connect4".to_owned(),
                PreGameMessage::LanguageOption => "language option".to_owned(),
            },
        }
    }

    pub fn get_signature_static() -> &'static str {
        "PreGameFeature"
    }
}

impl Feature for PreGameFeature {
    fn get_orders(&mut self) -> (Vec<Order>, bool) {
        match self.pre_game_phase {
            PreGamePhase::Ready => {
                self.pre_game_phase = PreGamePhase::ReadLanguageCache;
                (
                    vec![
                        Order::create_feature_id(self.get_signature()),
                        Order::message(self.translate(PreGameMessage::Start)),
                    ],
                    true,
                )
            }
            PreGamePhase::ReadLanguageCache => {
                (vec![Order::cache_read("language".to_owned())], true)
            }
            PreGamePhase::ChooseLanguageInput => (
                vec![Order::input(
                    0,
                    Some(self.translate(PreGameMessage::ChooseLanguage)),
                    Some(vec![
                        ("日本語".to_owned(), "j".to_owned()),
                        ("English".to_owned(), "e".to_owned()),
                    ]),
                    None,
                )],
                true,
            ),
            PreGamePhase::WriteLanguageCache => {
                // 行き先が ChooseGameInput なのは違和感
                // 呼び出し元に戻すべき
                self.pre_game_phase = PreGamePhase::ChooseGameInput;
                let mut orders = vec![];
                if let Some(language) = self.language.as_ref() {
                    match language {
                        Language::JA => {
                            orders.push(Order::cache_create_or_update(
                                "language".to_owned(),
                                "JA".to_owned(),
                            ));
                        }
                        Language::EN => {
                            orders.push(Order::cache_create_or_update(
                                "language".to_owned(),
                                "EN".to_owned(),
                            ));
                        }
                    }
                }
                (orders, true)
            }
            PreGamePhase::ChooseGameInput => (
                vec![Order::input(
                    0,
                    Some(self.translate(PreGameMessage::SelectGame)),
                    Some(vec![
                        (self.translate(PreGameMessage::Gcp), "h".to_owned()),
                        (self.translate(PreGameMessage::GuessingGame), "g".to_owned()),
                        (self.translate(PreGameMessage::Connect4), "c".to_owned()),
                        (
                            self.translate(PreGameMessage::LanguageOption),
                            "l".to_owned(),
                        ),
                    ]),
                    None,
                )],
                true,
            ),
            PreGamePhase::GameMain => {
                if let Some(feature) = self.child_feature.as_mut() {
                    let (orders, continue_flag) = feature.get_orders();
                    if orders.is_empty() || !continue_flag {
                        self.pre_game_phase = PreGamePhase::PreGameEnd;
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
            PreGamePhase::PreGameEnd => (
                vec![Order::input(
                    0,
                    Some(self.translate(PreGameMessage::End)),
                    None,
                    None,
                )],
                false,
            ),
        }
    }
    fn input(&mut self, input: &FeatureInput) {
        match self.pre_game_phase {
            PreGamePhase::ChooseLanguageInput => {
                if let Some(str_value) = input.get_str_value() {
                    match str_value.as_str() {
                        "j" => {
                            self.language = Some(Language::JA);
                        }
                        "e" => {
                            self.language = Some(Language::EN);
                        }
                        _ => return,
                    }
                }
                self.pre_game_phase = PreGamePhase::WriteLanguageCache;
            }
            PreGamePhase::ChooseGameInput => {
                if let Some(str_value) = input.get_str_value() {
                    match str_value.as_str() {
                        "h" => {
                            self.child_feature =
                                Some(Box::new(GCPFeature::new(self.language, self.seed)));
                            self.chosen_game = Some(Games::GCP);
                            self.pre_game_phase = PreGamePhase::GameMain;
                        }
                        "g" => {
                            let mut game_operator_setting_feature = GameOperatorSettingFeature::new(
                                Games::GuessingGame.get_player_number(),
                                self.language,
                            );
                            game_operator_setting_feature.set_feature(Box::new(
                                GuessingGameFeature::new(self.language, self.seed),
                            ));
                            self.child_feature = Some(Box::new(game_operator_setting_feature));
                            self.chosen_game = Some(Games::GuessingGame);
                            self.pre_game_phase = PreGamePhase::GameMain;
                        }
                        "c" => {
                            let mut game_operator_setting_feature = GameOperatorSettingFeature::new(
                                Games::Connect4.get_player_number(),
                                self.language,
                            );
                            game_operator_setting_feature
                                .set_feature(Box::new(Connect4Feature::new()));
                            self.child_feature = Some(Box::new(game_operator_setting_feature));
                            self.chosen_game = Some(Games::Connect4);
                            self.pre_game_phase = PreGamePhase::GameMain;
                        }
                        "l" => {
                            self.pre_game_phase = PreGamePhase::ChooseLanguageInput;
                        }
                        _ => {}
                    }
                }
            }
            PreGamePhase::GameMain => {
                if let Some(feature) = self.child_feature.as_mut() {
                    feature.input(input);
                }
            }
            PreGamePhase::PreGameEnd => {
                // graceful shutdown 用
            }
            PreGamePhase::Ready
            | PreGamePhase::ReadLanguageCache
            | PreGamePhase::WriteLanguageCache => panic!(),
        }
    }

    fn cache_input(&mut self, value: Option<String>) {
        match self.pre_game_phase {
            PreGamePhase::ReadLanguageCache => {
                if let Some(str_value) = value {
                    match str_value.as_str() {
                        "JA" => {
                            self.language = Some(Language::JA);
                            self.pre_game_phase = PreGamePhase::ChooseGameInput;
                        }
                        "EN" => {
                            self.language = Some(Language::EN);
                            self.pre_game_phase = PreGamePhase::ChooseGameInput;
                        }
                        _ => {
                            self.pre_game_phase = PreGamePhase::ChooseLanguageInput;
                        }
                    }
                } else {
                    self.pre_game_phase = PreGamePhase::ChooseLanguageInput;
                }
            }
            _ => panic!(),
        }
    }

    fn timeout(&mut self) {
        match self.pre_game_phase {
            PreGamePhase::GameMain => {
                if let Some(feature) = self.child_feature.as_mut() {
                    feature.timeout();
                } else {
                    panic!()
                }
            }
            _ => {
                panic!()
            }
        }
    }

    fn operator_created(&mut self, group_id: String) {
        if let Some(feature) = self.child_feature.as_mut() {
            feature.operator_created(group_id);
        }
    }

    fn set_feature_to_operator(&mut self, operator: &mut Box<dyn Operator>) {
        // Operator 自体はランナーが保持するが、ランナー側で特定の Feature をインスタンス化することはしないので、ここでセットする
        match &self.chosen_game {
            None => panic!(),
            Some(game) => match game {
                Games::GCP => panic!(),
                Games::GuessingGame => {
                    let mut feature = GuessingGameFeature::new(None, self.seed);
                    feature.get_orders();
                    operator.set_cpu_if_feature(Box::new(feature))
                }
                Games::Connect4 => {
                    let mut feature = Connect4Feature::new();
                    feature.get_orders();
                    operator.set_cpu_if_feature(Box::new(feature))
                }
            },
        }
    }

    fn set_feature_id(&mut self, signature: &'static str, feature_id: FeatureId) {
        if signature == self.get_signature() {
            self.feature_id = Some(feature_id);
        } else if let Some(feature) = self.child_feature.as_mut() {
            feature.set_feature_id(signature, feature_id);
        }
    }

    fn get_feature_id(&self) -> Option<FeatureId> {
        self.feature_id
    }

    fn get_signature(&self) -> String {
        Self::get_signature_static().to_owned()
    }
}
