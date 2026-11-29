use crate::feature::FeatureInput;
use crate::feature::cpu_if::CpuIf;
use std::pin::Pin;

#[derive(Clone)]
pub enum OperatorType {
    Human,
    CPU,
    Network,
}

pub trait Operator {
    fn get_feature(&mut self) -> &mut Option<Box<dyn CpuIf>>;

    fn send_input(&mut self, i: &FeatureInput) {
        if let Some(feature) = self.get_feature() {
            feature.input(i);
        } else {
            println!("panic silent");
        }
    }

    fn async_send_input(&mut self, i: &FeatureInput) -> Pin<Box<dyn Future<Output = ()> + '_>> {
        self.send_input(i);
        Box::pin(async {})
    }

    fn receive_input(&mut self) -> Option<FeatureInput>;

    fn async_receive_input(&mut self) -> Pin<Box<dyn Future<Output = Option<FeatureInput>> + '_>> {
        let input = self.receive_input();
        Box::pin(async { input })
    }

    fn set_cpu_if_feature(&mut self, cpu_if: Box<dyn CpuIf>);

    fn get_operator_type(&self) -> OperatorType;
}
