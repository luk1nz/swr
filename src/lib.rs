mod app;
mod event;
mod game;
mod platform;
mod renderer;

pub use app::App;
pub use event::Event;
pub use game::Game;
pub use platform::window::WindowConfig;
pub use renderer::{Color, Renderer};
