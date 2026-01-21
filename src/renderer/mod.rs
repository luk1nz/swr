mod color;
mod command;
mod context;
mod target;

pub use color::Color;
pub(crate) use target::Framebuffer;

use crate::{
    WindowConfig,
    renderer::{
        command::{Command, CommandBuffer},
        context::RenderContext,
    },
};

pub struct Renderer {
    fb: Framebuffer,
    cb: CommandBuffer,
}

impl Renderer {
    pub fn new(config: &WindowConfig) -> Self {
        Self {
            fb: Framebuffer::new(config.width, config.height),
            cb: CommandBuffer::new(),
        }
    }

    pub fn clear(&mut self, color: Color) {
        self.cb.add(Command::Clear(color));
    }

    pub(crate) fn framebuffer(&self) -> &Framebuffer {
        &self.fb
    }

    pub(crate) fn flush(&mut self) {
        let ctx = RenderContext::new();
        ctx.execute(&self.cb, &mut self.fb);
        self.cb.reset();
    }
}
