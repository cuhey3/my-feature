use my_feature_core::drawer::Drawer;
use my_feature_core::feature::FeatureId;
use std::collections::HashMap;

pub struct DrawerManager {
    map: HashMap<FeatureId, Box<dyn Drawer>>,
}

impl DrawerManager {
    pub fn new() -> Self {
        DrawerManager {
            map: Default::default(),
        }
    }

    pub fn add_drawer(&mut self, feature_id: FeatureId, drawer: Box<dyn Drawer>) {
        self.map.insert(feature_id, drawer);
    }

    pub fn get_mut_drawer(&mut self, feature_id: FeatureId) -> Option<&mut Box<dyn Drawer>> {
        self.map.get_mut(&feature_id)
    }

    pub fn has_drawer(&self, feature_id: FeatureId) -> bool {
        self.map.contains_key(&feature_id)
    }
}

impl Default for DrawerManager {
    fn default() -> Self {
        Self::new()
    }
}
