use crate::element_feature::ElementFeature;
use crate::element_management_feature::ElementManagementFeature;
use my_feature_core::Order;
use my_feature_core::feature::Feature;
use my_feature_tools::drawer_manager::DrawerManager;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen_test::console_log;

#[wasm_bindgen]
pub struct ElementManager {
    drawer_manager: DrawerManager,
    emf: ElementManagementFeature,
    input_is_locking: bool,
}

#[wasm_bindgen]
impl ElementManager {
    #[wasm_bindgen(constructor)]
    pub fn new() -> ElementManager {
        ElementManager {
            drawer_manager: DrawerManager::new(),
            emf: ElementManagementFeature::new(),
            input_is_locking: false,
        }
    }

    fn order_loop(&mut self) -> Option<String> {
        let (orders, _) = self.emf.get_orders();
        for order in orders {
            match order {
                Order::Draw(_, feature_id, drawable_data) => {
                    if let Some(feature_id) = feature_id
                        && let Some(drawer) =
                            self.get_mut_drawer_manager().get_mut_drawer(feature_id)
                    {
                        drawer.additional_draw(0, drawable_data);
                    }
                }

                Order::Message(message) => {
                    console_log!("{}", message);
                }
                Order::Result(value) => return Some(value),
                _ => {}
            }
        }
        None
    }

    pub async fn mouse_move(&mut self, x: f64, y: f64) -> Option<String> {
        self.emf.mouse_move(x, y);
        self.order_loop()
    }

    pub async fn mouse_down(&mut self, x: f64, y: f64) -> Option<String> {
        self.emf.mouse_down(x, y);
        self.order_loop()
    }

    pub async fn mouse_up(&mut self, x: f64, y: f64) -> Option<String> {
        self.emf.mouse_up(x, y);
        self.order_loop()
    }

    pub fn lock_input(&mut self) {
        self.input_is_locking = true;
    }

    pub fn unlock_input(&mut self) {
        self.input_is_locking = false;
    }

    pub fn input_is_locked(&self) -> bool {
        self.input_is_locking
    }
}

impl ElementManager {
    pub fn get_mut_drawer_manager(&mut self) -> &mut DrawerManager {
        &mut self.drawer_manager
    }

    pub fn get_mut_emf(&mut self) -> &mut ElementManagementFeature {
        &mut self.emf
    }
}

impl Default for ElementManager {
    fn default() -> Self {
        ElementManager::new()
    }
}
