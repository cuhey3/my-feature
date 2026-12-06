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
    send_to: Option<FeatureId>,
    command_string: CommandString,
    command_args: Vec<CommandArg>,
}

impl FeatureCommand {
    pub fn new(
        send_to: Option<FeatureId>,
        command_string: CommandString,
        command_args: Vec<CommandArg>,
    ) -> FeatureCommand {
        FeatureCommand {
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

    pub fn get_send_to_feature_id(&self) -> Option<FeatureId> {
        self.send_to
    }
}
