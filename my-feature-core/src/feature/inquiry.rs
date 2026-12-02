use crate::feature::FeatureId;
pub type InquiryString = String;

#[derive(Clone)]
pub enum InquiryValue {
    String(String),
    Usize(usize),
    U64(u64),
    Isize(isize),
    F64(f64),
    Bool(bool),
}

#[derive(Clone)]
pub struct Inquiry {
    questioner_feature_id: FeatureId,
    answerer_feature_id: FeatureId,
    inquiry_string: InquiryString,
    inquiry_question_args: Vec<InquiryValue>,
    inquiry_answer_values: Vec<InquiryValue>,
}

impl Inquiry {
    pub fn new(
        questioner_feature_id: FeatureId,
        answerer_feature_id: FeatureId,
        inquiry_string: InquiryString,
        inquiry_question_args: Vec<InquiryValue>,
    ) -> Inquiry {
        Inquiry {
            questioner_feature_id,
            answerer_feature_id,
            inquiry_string,
            inquiry_question_args,
            inquiry_answer_values: vec![],
        }
    }

    pub fn is_to_me(&self, feature_id: Option<FeatureId>) -> bool {
        self.is_to_me_question(feature_id) || self.is_to_me_answer(feature_id)
    }

    pub fn is_to_me_question(&self, feature_id: Option<FeatureId>) -> bool {
        let Some(feature_id) = feature_id else {
            return false;
        };
        // 「私へのクエスチョン」だから回答者が私
        // まだ回答が入っていない（問い合わせている以上回答済みで empty は有り得ない）
        self.answerer_feature_id == feature_id && self.get_answer_values().is_empty()
    }

    pub fn is_to_me_answer(&self, feature_id: Option<FeatureId>) -> bool {
        let Some(feature_id) = feature_id else {
            return false;
        };
        // 「私への回答」だから質問者が私
        // 回答が入っている（問い合わせている以上回答済みで empty は有り得ない）
        self.questioner_feature_id == feature_id && !self.get_answer_values().is_empty()
    }

    pub fn get_inquiry_string(&self) -> &InquiryString {
        &self.inquiry_string
    }

    pub fn get_question_args(&self) -> &Vec<InquiryValue> {
        &self.inquiry_question_args
    }

    pub fn get_answer_values(&self) -> &Vec<InquiryValue> {
        &self.inquiry_answer_values
    }

    pub fn set_answer_values(&mut self, values: Vec<InquiryValue>) {
        self.inquiry_answer_values = values;
    }

    pub fn is_answered(&self) -> bool {
        !self.inquiry_answer_values.is_empty()
    }

    pub fn get_questioner_feature_id(&self) -> FeatureId {
        self.questioner_feature_id
    }

    pub fn get_answerer_feature_id(&self) -> FeatureId {
        self.answerer_feature_id
    }
}
