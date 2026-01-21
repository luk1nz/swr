use swr::{App, Color, Game, Renderer, WindowConfig};

pub struct MyGame;

impl Game for MyGame {
    fn update(&mut self, _events: &[swr::Event]) {
        ()
    }

    fn render(&mut self, renderer: &mut Renderer) {
        renderer.clear(Color::BLUE);
    }
}

pub fn main() {
    App::new()
        .create_window(WindowConfig::default())
        .run(MyGame);
}
