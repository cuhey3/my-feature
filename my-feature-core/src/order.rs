use crate::drawer::{DrawableData, InputDrawableData};
use crate::feature::feature_command::FeatureCommand;
use crate::feature::inquiry::Inquiry;
use crate::operator::OperatorType;
use crate::{FeatureId, TimeOutSetting};

pub enum Order {
    Input(usize, InputDrawableData, Option<TimeOutSetting>),
    OperatorInput(String, usize, InputDrawableData, Option<TimeOutSetting>),
    CreateOperator(String, OperatorType),
    Message(String),
    CacheRead(String),
    CacheUpdateOrCreate(String, String),
    CreateFeatureId(String),
    Draw(String, Option<FeatureId>, Box<dyn DrawableData>),
    SendCommand(FeatureCommand),
    Inquiry(Inquiry),
    Result(String),
    CreateDrawableData(FeatureId, FeatureId),
}

impl Order {
    pub fn message(m: String) -> Order {
        Order::Message(m)
    }

    pub fn operator(group_id: String, operator_type: OperatorType) -> Order {
        Order::CreateOperator(group_id, operator_type)
    }

    pub fn draw(feature_id: Option<FeatureId>, drawable_data: Box<dyn DrawableData>) -> Order {
        Order::Draw(drawable_data.get_signature(), feature_id, drawable_data)
    }
    pub fn input(
        operator_index: usize,
        message: Option<String>,
        label_values: Option<Vec<(String, String)>>,
        time_out_setting: Option<TimeOutSetting>,
    ) -> Order {
        let drawable_data = InputDrawableData::new(message, label_values);
        Order::Input(operator_index, drawable_data, time_out_setting)
    }

    pub fn operator_input(
        group_id: String,
        operator_index: usize,
        input_drawable_data: InputDrawableData,
        time_out_setting: Option<TimeOutSetting>,
    ) -> Order {
        Order::OperatorInput(
            group_id,
            operator_index,
            input_drawable_data,
            time_out_setting,
        )
    }

    pub fn cache_read(key: String) -> Order {
        Order::CacheRead(key)
    }

    pub fn cache_create_or_update(key: String, value: String) -> Order {
        Order::CacheUpdateOrCreate(key, value)
    }

    pub fn result(value: String) -> Order {
        Order::Result(value)
    }

    pub fn create_feature_id(signature: String) -> Order {
        Order::CreateFeatureId(signature)
    }

    pub fn create_drawable_data(
        to_create_feature_id: FeatureId,
        to_set_feature_id: FeatureId,
    ) -> Order {
        Order::CreateDrawableData(to_create_feature_id, to_set_feature_id)
    }
}
