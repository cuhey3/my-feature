use std::any::Any;

mod drawable_data;
mod input_drawable_data;

pub use drawable_data::DrawableData;
pub use input_drawable_data::InputDrawableData;

pub trait Drawer {
    fn draw(&mut self, draw_type: usize, data: Box<dyn Any + 'static>);
    fn additional_draw(&self, _draw_type: usize, _data: Box<dyn Any + 'static>) {}
}
