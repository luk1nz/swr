pub struct WindowConfig<'a> {
    pub title: &'a str,
    pub width: u32,
    pub height: u32,
}

impl Default for WindowConfig<'_> {
    fn default() -> Self {
        Self {
            title: "SWR",
            width: 800,
            height: 600,
        }
    }
}

pub(crate) trait PlatformWindow: 'static {}
