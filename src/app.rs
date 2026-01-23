use crate::platform::window::WindowConfig;
use crate::platform::{NativePlatform, NativeWindow, Platform};
use crate::renderer::Renderer;
use crate::{Event, Game};

pub struct App {
    platform: NativePlatform,
    window: Option<NativeWindow>,
    renderer: Option<Renderer>,
}

impl App {
    pub fn new() -> Self {
        Self {
            platform: NativePlatform::new(),
            window: None,
            renderer: None,
        }
    }

    pub fn create_window(mut self, config: WindowConfig) -> Self {
        self.window = Some(self.platform.create_window(&config));
        self.renderer = Some(Renderer::new(&config));
        self
    }

    pub fn run<G: Game>(mut self, mut game: G) {
        let mut events: Vec<Event> = Vec::with_capacity(10000);
        let renderer = self.renderer.as_mut().unwrap();
        let window = self.window.as_ref().unwrap();

        loop {
            while let Some(event) = self.platform.poll_event() {
                if let Event::WindowResized { w, h } = event {
                    renderer.resize(w, h);
                }

                if let Event::Quit = event {
                    return;
                }

                events.push(event);
            }

            // Update
            game.update(&events);

            // Render
            game.render(renderer);
            renderer.flush();
            window.present(renderer.framebuffer());

            // Cleanup
            events.clear();
        }
    }
}
