use my_feature_core::Language;
use my_feature_core::drawer::DrawableData;
use std::any::Any;

pub enum GCPMessage {
    Start,
    InputHand,
    TimeOut,
    Tie,
    OneGameResult,
    ContinueInput,
    EndGame,
    RockLabel,
    PaperLabel,
    ScissorsLabel,
    RockValue,
    PaperValue,
    ScissorsValue,
}

#[derive(Clone)]
pub struct GCPDrawableData {
    win_count: usize,
    lose_count: usize,
    player_is_recent_winner: Option<bool>,
    cpu_recent_hand_str: String,
    language: Language,
}

impl GCPDrawableData {
    pub fn new(language: Language) -> GCPDrawableData {
        GCPDrawableData {
            win_count: 0,
            lose_count: 0,
            player_is_recent_winner: None,
            cpu_recent_hand_str: "".to_string(),
            language,
        }
    }

    pub fn get_language(&self) -> &Language {
        &self.language
    }

    pub fn get_win_count(&self) -> usize {
        self.win_count
    }

    pub fn increment_win_count(&mut self) {
        self.win_count += 1;
    }

    pub fn get_lose_count(&self) -> usize {
        self.lose_count
    }

    pub fn increment_lose_count(&mut self) {
        self.lose_count += 1;
    }

    pub fn player_is_recent_winner(&self) -> Option<bool> {
        self.player_is_recent_winner
    }

    pub fn set_player_is_recent_winner(&mut self, value: Option<bool>) {
        self.player_is_recent_winner = value;
    }

    pub fn set_cpu_recent_hand_str(&mut self, hand_str: String) {
        self.cpu_recent_hand_str = hand_str;
    }

    pub fn translate(&self, gcp_message: GCPMessage) -> String {
        match self.language {
            Language::JA => match gcp_message {
                GCPMessage::Start => "ゲームを開始しました。",
                GCPMessage::InputHand => "じゃーんけーん…（あなたの手を入力）",
                GCPMessage::TimeOut => "時間切れ！",
                GCPMessage::Tie => "あいこ！",
                GCPMessage::OneGameResult => {
                    let exp = if let Some(b) = self.player_is_recent_winner {
                        if b { "勝ち" } else { "負け" }
                    } else {
                        ""
                    };
                    return format!(
                        "{}！あなたの{}（あなたの{}勝{}敗）",
                        self.cpu_recent_hand_str, exp, self.win_count, self.lose_count
                    );
                }
                GCPMessage::ContinueInput => "続けますか？",
                GCPMessage::EndGame => "お疲れ様でした。",
                GCPMessage::RockLabel => "グー",
                GCPMessage::PaperLabel => "パー",
                GCPMessage::ScissorsLabel => "チョキ",
                GCPMessage::RockValue => "g",
                GCPMessage::PaperValue => "p",
                GCPMessage::ScissorsValue => "c",
            },
            Language::EN => match gcp_message {
                GCPMessage::Start => "start gcp game.",
                GCPMessage::InputHand => "rock, paper, scissors, Shoot! (input your hand)",
                GCPMessage::TimeOut => "time out!",
                GCPMessage::Tie => "tie!",
                GCPMessage::OneGameResult => {
                    let exp = if let Some(b) = self.player_is_recent_winner {
                        if b { "win" } else { "lose" }
                    } else {
                        ""
                    };
                    return format!(
                        "{}！you {}（{} win, {} lose）",
                        self.cpu_recent_hand_str, exp, self.win_count, self.lose_count
                    );
                }
                GCPMessage::ContinueInput => "continue？",
                GCPMessage::EndGame => "good game!",
                GCPMessage::RockLabel => "rock",
                GCPMessage::PaperLabel => "paper",
                GCPMessage::ScissorsLabel => "scissors",
                GCPMessage::RockValue => "r",
                GCPMessage::PaperValue => "p",
                GCPMessage::ScissorsValue => "s",
            },
        }
        .to_owned()
    }
}

impl DrawableData for GCPDrawableData {
    fn get_signature(&self) -> String {
        "GCPDrawableData".to_string()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
