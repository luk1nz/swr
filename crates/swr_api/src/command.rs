use crate::image::ImageId;

pub enum Command {
    BeginRendering { color_attachment: ImageId },
    Draw,
    EndRendering,
}

enum CommandBufferState {
    Initial,
    Recording,
    Executable,
}

const INIT_COMMAND_SIZE: usize = 10000;

pub struct CommandBuffer {
    pub(crate) commands: Vec<Command>,
    state: CommandBufferState,
}

impl CommandBuffer {
    pub fn new() -> Self {
        Self {
            commands: Vec::with_capacity(INIT_COMMAND_SIZE),
            state: CommandBufferState::Initial,
        }
    }

    pub fn begin(&mut self) {
        assert!(matches!(self.state, CommandBufferState::Initial));
        self.state = CommandBufferState::Recording;
    }

    pub fn end(&mut self) {
        assert!(matches!(self.state, CommandBufferState::Recording));
        self.state = CommandBufferState::Executable;
    }

    pub fn add(&mut self, command: Command) {
        assert!(matches!(self.state, CommandBufferState::Recording));
        self.commands.push(command);
    }

    pub fn reset(&mut self) {
        self.commands.clear();
        self.state = CommandBufferState::Initial;
    }
}
