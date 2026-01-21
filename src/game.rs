use crate::{Event, renderer::Renderer};

pub trait Game {
    fn update(&mut self, events: &[Event]);
    fn render(&mut self, renderer: &mut Renderer);
}
