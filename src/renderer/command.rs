use crate::Color;

const COMMAND_CAPACITY: usize = 2000;

pub(crate) enum Command {
    Clear(Color),
    SetPixel {
        x: u32,
        y: u32,
        color: Color,
    },
    DrawLine {
        x1: u32,
        y1: u32,
        x2: u32,
        y2: u32,
        color: Color,
    },
}

pub(crate) struct CommandBuffer {
    commands: Vec<Command>,
}

impl CommandBuffer {
    pub(crate) fn new() -> Self {
        Self {
            commands: Vec::with_capacity(COMMAND_CAPACITY),
        }
    }

    pub(crate) fn add(&mut self, command: Command) {
        self.commands.push(command);
    }

    pub(crate) fn reset(&mut self) {
        self.commands.clear();
    }

    pub(crate) fn commands(&self) -> &[Command] {
        &self.commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_command_buffer_is_empty() {
        let cb = CommandBuffer::new();
        assert_eq!(cb.commands().len(), 0);
    }

    #[test]
    fn add_clear_command() {
        let mut cb = CommandBuffer::new();
        cb.add(Command::Clear(Color::RED));
        assert_eq!(cb.commands().len(), 1);
    }

    #[test]
    fn add_multiple_commands() {
        let mut cb = CommandBuffer::new();
        cb.add(Command::Clear(Color::RED));
        cb.add(Command::Clear(Color::BLUE));
        assert_eq!(cb.commands().len(), 2);
    }

    #[test]
    fn commands_returns_slice_in_order() {
        let mut cb = CommandBuffer::new();
        cb.add(Command::Clear(Color::GREEN));

        let cmds = cb.commands();
        assert!(matches!(cmds[0], Command::Clear(_)));
    }
}
