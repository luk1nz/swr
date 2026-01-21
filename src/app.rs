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
        loop {
            while let Some(event) = self.platform.poll_event() {
                events.push(event);
            }

            if events.iter().any(|e| matches!(e, Event::Quit)) {
                return;
            }

            // Update
            game.update(&events);

            // Render
            let renderer = self.renderer.as_mut().unwrap();
            game.render(renderer);
            renderer.flush();
            self.window
                .as_ref()
                .unwrap()
                .present(renderer.framebuffer());

            // Cleanup
            events.clear();
        }
    }
}
