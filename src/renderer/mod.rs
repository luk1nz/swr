mod color;
mod command;
mod queue;
mod target;

pub use color::Color;
pub(crate) use target::Framebuffer;

use crate::{
    WindowConfig,
    renderer::{
        command::{Command, CommandBuffer},
        queue::Queue,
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

    pub fn width(&self) -> u32 {
        self.fb.width()
    }

    pub fn height(&self) -> u32 {
        self.fb.height()
    }

    pub fn clear(&mut self, color: Color) {
        self.cb.add(Command::Clear(color));
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        self.fb.resize(w, h);
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        self.cb.add(Command::SetPixel { x, y, color });
    }

    pub fn draw_line(&mut self, x1: u32, y1: u32, x2: u32, y2: u32, color: Color) {
        self.cb.add(Command::DrawLine {
            x1,
            y1,
            x2,
            y2,
            color,
        })
    }

    pub(crate) fn framebuffer(&self) -> &Framebuffer {
        &self.fb
    }

    pub(crate) fn flush(&mut self) {
        let queue = Queue::new();
        queue.submit(&self.cb, &mut self.fb);
        self.cb.reset();
    }
}
