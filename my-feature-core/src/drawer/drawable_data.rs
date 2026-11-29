use std::any::Any;

pub trait DrawableData: Any {
    fn get_signature(&self) -> String;

    fn as_any(&self) -> &dyn Any;
}
