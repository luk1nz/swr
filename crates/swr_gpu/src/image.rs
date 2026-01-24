#[derive(Clone, Copy)]
pub enum Format {
    RGBA8,
    D32,
}

pub enum Type {
    OneD,
    TwoD,
    ThreeD,
}

#[derive(Clone, Copy)]
pub struct Extent3D {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
}

pub struct Image {
    data: Vec<u8>,
    pub format: Format,
    pub extent: Extent3D,
}

impl Image {
    pub fn new(format: Format, extent: Extent3D) -> Self {
        let bytes_per_pixel = match format {
            Format::RGBA8 => 4,
            Format::D32 => 4,
        };

        let size = (extent.width * extent.height) as usize * bytes_per_pixel;
        Self {
            data: vec![0; size],
            format,
            extent,
        }
    }

    pub(crate) fn put_pixel(&mut self, x: u32, y: u32, color: [u8; 4]) {
        let offset = (y * self.extent.width + x) as usize * 4;
        self.data[offset..offset + 4].copy_from_slice(&color);
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let offset = (y * self.extent.width + x) as usize * 4;
        [
            self.data[offset],
            self.data[offset + 1],
            self.data[offset + 2],
            self.data[offset + 3],
        ]
    }
}
