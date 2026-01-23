use swr::{App, Color, Game, Renderer, WindowConfig};

pub struct MyGame;

impl Game for MyGame {
    fn update(&mut self, _events: &[swr::Event]) {}

    fn render(&mut self, renderer: &mut Renderer) {
        renderer.clear(Color::BLACK);

        let block_size = 20;
        let w = renderer.width();
        let h = renderer.height();

        // Top-left: RED
        for y in 0..block_size {
            for x in 0..block_size {
                renderer.set_pixel(x, y, Color::RED);
            }
        }

        // Top-right: GREEN
        for y in 0..block_size {
            for x in (w - block_size)..w {
                renderer.set_pixel(x, y, Color::GREEN);
            }
        }

        // Bottom-left: BLUE
        for y in (h - block_size)..h {
            for x in 0..block_size {
                renderer.set_pixel(x, y, Color::BLUE);
            }
        }

        // Bottom-right: WHITE
        for y in (h - block_size)..h {
            for x in (w - block_size)..w {
                renderer.set_pixel(x, y, Color::WHITE);
            }
        }
    }
}

pub fn main() {
    App::new()
        .create_window(WindowConfig::default())
        .run(MyGame);
}
