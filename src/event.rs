#[derive(Debug, Clone, Copy)]
pub enum Event {
    NotImplemented,
    Quit,
    WindowResized { w: u32, h: u32 },
}
