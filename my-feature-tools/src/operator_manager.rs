use my_feature_core::feature::FeatureInput;
use my_feature_core::{Operator, OperatorType};
use std::collections::HashMap;

pub struct OperatorManager {
    default_human_operator: Box<dyn Operator>,
    operators_map: HashMap<String, Vec<Box<dyn Operator>>>,
    operator_types_map: HashMap<String, Vec<OperatorType>>,
}

impl OperatorManager {
    pub fn new(default_human_operator: Box<dyn Operator>) -> Self {
        Self {
            default_human_operator,
            operator_types_map: HashMap::new(),
            operators_map: HashMap::new(),
        }
    }

    pub fn operator_is_default_human_operator(&self, group_id: String, index: usize) -> bool {
        if let Some(operator_types) = self.operator_types_map.get(&group_id) {
            if let Some(operator_type) = operator_types.get(index) {
                matches!(operator_type, OperatorType::Human)
            } else {
                panic!()
            }
        } else {
            panic!()
        }
    }

    pub fn operator_is_network_operator(&self, group_id: String, index: usize) -> bool {
        if let Some(operator_types) = self.operator_types_map.get(&group_id) {
            if let Some(operator_type) = operator_types.get(index) {
                matches!(operator_type, OperatorType::Network)
            } else {
                panic!()
            }
        } else {
            panic!()
        }
    }

    pub fn get_mut_default_operator(&mut self) -> &mut Box<dyn Operator> {
        &mut self.default_human_operator
    }

    pub fn add_operator_to_group(
        &mut self,
        group_id: String,
        operator_type: OperatorType,
        operator: Box<dyn Operator>,
    ) {
        if let Some(operators) = self.operators_map.get_mut(&group_id) {
            operators.push(operator);
        } else {
            self.operators_map
                .insert(group_id.to_owned(), vec![operator]);
        }
        if let Some(operator_types) = self.operator_types_map.get_mut(&group_id) {
            operator_types.push(operator_type);
        } else {
            self.operator_types_map
                .insert(group_id, vec![operator_type]);
        }
    }

    pub fn get_mut_operator(
        &mut self,
        group_id: &str,
        index: usize,
    ) -> Option<&mut Box<dyn Operator>> {
        if let Some(operator_type) = self.operator_types_map.get(group_id)?.get(index) {
            match operator_type {
                OperatorType::Human => Some(&mut self.default_human_operator),
                _ => {
                    if let Some(operators) = self.operators_map.get_mut(group_id) {
                        operators.get_mut(index)
                    } else {
                        None
                    }
                }
            }
        } else {
            None
        }
    }

    // TODO
    // この関数を利用するような OrderType を書く
    pub fn remove_operator_group(&mut self, group_id: &str) {
        self.operators_map.remove(group_id);
        self.operator_types_map.remove(group_id);
    }

    pub async fn async_input_to_group(
        &mut self,
        group_id: &str,
        input: &FeatureInput,
        skip_index: Option<usize>,
    ) {
        if let Some(operators) = self.operators_map.get_mut(group_id) {
            let skip_index = skip_index.unwrap_or(operators.len());
            for i in 0..operators.len() {
                if skip_index == i {
                    continue;
                }
                if let Some(operator) = operators.get_mut(i) {
                    operator.async_send_input(input).await;
                }
            }
        }
    }

    // TODO
    // ちゃんと index を使って swapする
    pub fn swap_operators(&mut self, group_id: &str) {
        if let Some(operators) = self.operators_map.get_mut(group_id) {
            // TODO
            // ちゃんと index を使って swapする
            operators.reverse();
        }
        if let Some(operators) = self.operator_types_map.get_mut(group_id) {
            // TODO
            // ちゃんと index を使って swapする
            operators.reverse();
        }
    }
}
