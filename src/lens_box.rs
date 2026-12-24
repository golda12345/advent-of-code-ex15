use crate::parse_input;

#[derive(Default)]
pub(crate) struct Box {
    pub(crate) commands: Vec<parse_input::Command>,
}

impl Box {
    pub(crate) fn add_command(&mut self, command: parse_input::Command) {
        if let Some(existing_command) = self
            .commands
            .iter_mut()
            .find(|comm| comm.label == command.label)
        {
            *existing_command = command;
        } else {
            self.commands.push(command);
        }
    }

    pub(crate) fn remove_command(&mut self, command: parse_input::Command) {
        if let Some(existing_command_index) = self
            .commands
            .iter_mut()
            .position(|comm| comm.label == command.label)
        {
            self.commands.remove(existing_command_index);
        }
    }
}
