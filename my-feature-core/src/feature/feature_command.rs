use crate::feature::FeatureId;

pub type CommandString = String;

#[derive(Clone)]
pub enum CommandArg {
    String(String),
    Usize(usize),
    U64(u64),
    Isize(isize),
    F64(f64),
    Bool(bool),
}

#[derive(Clone)]
pub struct FeatureCommand {
    send_from: FeatureId,
    send_to: FeatureId,
    command_string: CommandString,
    command_args: Vec<CommandArg>,
}

impl FeatureCommand {
    pub fn new(
        send_from: FeatureId,
        send_to: FeatureId,
        command_string: CommandString,
        command_args: Vec<CommandArg>,
    ) -> FeatureCommand {
        FeatureCommand {
            send_from,
            send_to,
            command_string,
            command_args,
        }
    }

    pub fn get_command_string(&self) -> &CommandString {
        &self.command_string
    }

    pub fn get_command_args(&self) -> &Vec<CommandArg> {
        &self.command_args
    }

    pub fn is_from_me(&self, feature_id: FeatureId) -> bool {
        self.send_from == feature_id
    }

    pub fn is_to_me(&self, feature_id: Option<FeatureId>) -> bool {
        feature_id == Some(self.send_to)
    }

    pub fn get_send_from_feature_id(&self) -> FeatureId {
        self.send_from
    }

    pub fn get_send_to_feature_id(&self) -> FeatureId {
        self.send_to
    }
}
