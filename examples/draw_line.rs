use swr::{App, Color, Game, Renderer, WindowConfig};

pub struct MyGame {
    angle: f32,
}

impl MyGame {
    fn new() -> Self {
        Self { angle: 0.0 }
    }
}

impl Game for MyGame {
    fn update(&mut self, _events: &[swr::Event]) {
        self.angle += 0.02;
    }

    fn render(&mut self, renderer: &mut Renderer) {
        renderer.clear(Color::BLACK);

        let w = renderer.width() as i32;
        let h = renderer.height() as i32;
        let cx = w / 2;
        let cy = h / 2;

        let num_lines = 32;
        let radius = (w.min(h) / 2 - 20) as f32;

        // Draw a rotating starburst pattern
        for i in 0..num_lines {
            let base_angle = (i as f32 / num_lines as f32) * std::f32::consts::TAU;
            let angle = base_angle + self.angle;

            let end_x = cx + (angle.cos() * radius) as i32;
            let end_y = cy + (angle.sin() * radius) as i32;

            // Color based on angle - creates a rainbow effect
            let hue = i as f32 / num_lines as f32;
            let color = hue_to_rgb(hue);

            renderer.draw_line(cx as u32, cy as u32, end_x as u32, end_y as u32, color);
        }

        // Draw a box around the edge to test horizontal/vertical lines
        let margin = 10u32;
        let right = (w - 1 - margin as i32) as u32;
        let bottom = (h - 1 - margin as i32) as u32;

        renderer.draw_line(margin, margin, right, margin, Color::WHITE); // top
        renderer.draw_line(right, margin, right, bottom, Color::WHITE); // right
        renderer.draw_line(right, bottom, margin, bottom, Color::WHITE); // bottom
        renderer.draw_line(margin, bottom, margin, margin, Color::WHITE); // left
    }
}

// Simple HSV to RGB (saturation and value both 1.0)
fn hue_to_rgb(hue: f32) -> Color {
    let h = hue * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;

    let (r, g, b) = match i % 6 {
        0 => (1.0, f, 0.0),
        1 => (1.0 - f, 1.0, 0.0),
        2 => (0.0, 1.0, f),
        3 => (0.0, 1.0 - f, 1.0),
        4 => (f, 0.0, 1.0),
        _ => (1.0, 0.0, 1.0 - f),
    };

    Color::new(r, g, b, 1.0)
}

pub fn main() {
    App::new()
        .create_window(WindowConfig::default())
        .run(MyGame::new());
}
