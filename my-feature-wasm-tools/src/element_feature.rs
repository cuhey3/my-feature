use my_feature_core::feature::Feature;

pub trait ElementFeature: Feature {
    fn mouse_is_inside(&self, x: f64, y: f64) -> bool;

    fn mouse_move(&mut self, x: f64, y: f64);

    fn mouse_down(&mut self, x: f64, y: f64);

    fn mouse_up(&mut self, x: f64, y: f64);
}
