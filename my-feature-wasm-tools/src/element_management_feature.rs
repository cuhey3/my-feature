use crate::element_feature::ElementFeature;
use my_feature_core::Order;
use my_feature_core::feature::{Feature, FeatureId, FeatureInput};

pub struct ElementManagementFeature {
    element_features: Vec<Box<dyn ElementFeature>>,
}

impl Feature for ElementManagementFeature {
    fn get_orders(&mut self) -> (Vec<Order>, bool) {
        let mut any_flag = false;
        let mut merged_orders = vec![];
        for feature in self.element_features.iter_mut() {
            let (mut orders, flag) = feature.get_orders();
            merged_orders.append(&mut orders);
            any_flag |= flag;
        }
        (merged_orders, any_flag)
    }

    fn input(&mut self, _input: &FeatureInput) {
        todo!()
    }

    fn set_feature_id(&mut self, _signature: &'static str, _feature_id: FeatureId) {
        todo!()
    }

    fn get_feature_id(&self) -> Option<FeatureId> {
        todo!()
    }

    fn get_signature(&self) -> String {
        "ElementManagementFeature".to_owned()
    }
}

impl ElementFeature for ElementManagementFeature {
    fn mouse_is_inside(&self, _x: f64, _y: f64) -> bool {
        todo!()
    }

    fn mouse_move(&mut self, x: f64, y: f64) {
        self.element_features
            .iter_mut()
            .for_each(|feature| feature.mouse_move(x, y));
    }

    fn mouse_down(&mut self, x: f64, y: f64) {
        self.element_features
            .iter_mut()
            .for_each(|feature| feature.mouse_down(x, y));
    }

    fn mouse_up(&mut self, x: f64, y: f64) {
        self.element_features
            .iter_mut()
            .for_each(|feature| feature.mouse_up(x, y));
    }
}

impl ElementManagementFeature {
    pub fn new() -> ElementManagementFeature {
        ElementManagementFeature {
            element_features: vec![],
        }
    }

    pub fn add_element_feature(&mut self, feature: Box<dyn ElementFeature>) {
        self.element_features.push(feature);
    }
}

impl Default for ElementManagementFeature {
    fn default() -> Self {
        ElementManagementFeature::new()
    }
}
