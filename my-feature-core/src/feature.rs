use crate::drawer::DrawableData;
use crate::feature::feature_command::FeatureCommand;
pub use crate::feature::feature_input::FeatureInput;
use crate::feature::inquiry::Inquiry;
use crate::{Operator, Order};
use std::any::Any;

pub mod cpu_if;
pub mod feature_command;
mod feature_input;
pub mod inquiry;

pub type FeatureId = u64;

pub trait Feature {
    fn get_orders(&mut self) -> (Vec<Order>, bool);

    fn input(&mut self, input: &FeatureInput);

    fn cache_input(&mut self, _value: Option<String>) {
        unimplemented!()
    }

    // 注意
    // timeout 処理を呼ばないことでタイムアウトを妨害することができる
    // この仕様はアプリケーション上の問題になりうる
    // ランナー側あるいは feature 側で実際の入力までの時間を計測して弾くべきである
    fn timeout(&mut self) {
        unimplemented!()
    }

    fn operator_created(&mut self, _group_id: String) {
        unimplemented!()
    }

    fn set_feature_to_operator(&mut self, _operator: &mut Box<dyn Operator>) {
        unimplemented!()
    }

    fn set_feature_id(&mut self, signature: &'static str, feature_id: FeatureId);

    fn get_feature_id(&self) -> Option<FeatureId>;

    fn get_signature(&self) -> String;

    fn receive_command(&mut self, _feature_command: &FeatureCommand) -> bool {
        unimplemented!()
    }

    fn receive_inquiry(&mut self, _inquiry: &mut Inquiry) {
        unimplemented!()
    }

    fn set_other_drawable_data(
        &mut self,
        _feature_id: &FeatureId,
        _other_drawable_data: Box<dyn Any + 'static>,
    ) {
        unimplemented!()
    }

    fn create_drawable_data(&mut self) -> Box<dyn DrawableData> {
        unimplemented!()
    }
}
