use crate::renderer::{command::{Command, CommandBuffer}, target::Framebuffer};

pub(crate) struct RenderContext {
}

impl RenderContext {
    pub(crate) fn new() -> Self {
        Self {}
    }

    pub(crate) fn execute(&self, cb: &CommandBuffer, target: &mut Framebuffer) {
        let commands = cb.commands();
        commands
            .iter()
            .for_each(|c| {
                match c {
                    Command::Clear(color) => target.clear(*color),
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Color;

    #[test]
    fn execute_clear_command() {
        let ctx = RenderContext::new();
        let mut fb = Framebuffer::new(10, 10);
        let mut cb = CommandBuffer::new();
        
        cb.add(Command::Clear(Color::RED));
        ctx.execute(&cb, &mut fb);
        
        // Verify all pixels are red (BGRA: b=0, g=0, r=255, a=255)
        let raw = fb.pixels_raw();
        assert_eq!(&raw[0..4], &[0, 0, 255, 255]);
    }

    #[test]
    fn execute_multiple_clears_uses_last() {
        let ctx = RenderContext::new();
        let mut fb = Framebuffer::new(5, 5);
        let mut cb = CommandBuffer::new();
        
        cb.add(Command::Clear(Color::RED));
        cb.add(Command::Clear(Color::BLUE));
        ctx.execute(&cb, &mut fb);
        
        // Should be blue, not red
        let raw = fb.pixels_raw();
        assert_eq!(&raw[0..4], &[255, 0, 0, 255]); // BGRA for blue
    }

    #[test]
    fn execute_empty_command_buffer() {
        let ctx = RenderContext::new();
        let mut fb = Framebuffer::new(2, 2);
        let cb = CommandBuffer::new();
        
        ctx.execute(&cb, &mut fb);
        
        // Framebuffer should remain default (transparent black)
        let raw = fb.pixels_raw();
        assert_eq!(&raw[0..4], &[0, 0, 0, 0]);
    }
}
