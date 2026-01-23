use crate::Color;

#[repr(C)]
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub(crate) struct Pixel {
    b: u8,
    g: u8,
    r: u8,
    a: u8,
}

pub(crate) struct Framebuffer {
    width: u32,
    height: u32,
    buffer: Vec<Pixel>,
}

impl Framebuffer {
    pub(crate) fn new(w: u32, h: u32) -> Self {
        Self {
            width: w,
            height: h,
            buffer: vec![Pixel::default(); (w * h) as usize],
        }
    }

    pub(crate) fn width(&self) -> u32 {
        self.width
    }

    pub(crate) fn height(&self) -> u32 {
        self.height
    }

    pub(crate) fn resize(&mut self, w: u32, h: u32) {
        self.width = w;
        self.height = h;
        self.buffer = vec![Pixel::default(); (w * h) as usize];
    }

    #[allow(dead_code)]
    pub(crate) fn pixel(&self, x: u32, y: u32) -> Pixel {
        let pixel_idx = (y * self.width + x) as usize;
        self.buffer[pixel_idx]
    }

    #[allow(dead_code)]
    pub(crate) fn pixels(&self) -> &[Pixel] {
        &self.buffer[..]
    }

    #[allow(dead_code)]
    pub(crate) fn pixels_mut(&mut self) -> &mut [Pixel] {
        &mut self.buffer
    }

    pub(crate) fn pixels_raw(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                self.buffer.as_ptr() as *const u8,
                self.buffer.len() * std::mem::size_of::<Pixel>(),
            )
        }
    }

    pub(crate) fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }

        let pixel_idx = (y * self.width + x) as usize;
        self.buffer[pixel_idx] = color.into();
    }

    pub(crate) fn clear(&mut self, color: Color) {
        let pixel: Pixel = color.into();
        self.buffer.iter_mut().for_each(|p| *p = pixel);
    }
}

impl From<Color> for Pixel {
    fn from(value: Color) -> Self {
        Self {
            b: (value.b * 255.0) as u8,
            g: (value.g * 255.0) as u8,
            r: (value.r * 255.0) as u8,
            a: (value.a * 255.0) as u8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_framebuffer_test() {
        let fb = Framebuffer::new(200, 100);
        assert_eq!(fb.width(), 200);
        assert_eq!(fb.height(), 100);
        assert_eq!(fb.pixels().len(), (200 * 100) as usize);
    }

    #[test]
    fn set_pixel_test() {
        let mut fb = Framebuffer::new(200, 100);
        fb.set_pixel(0, 3, Color::RED);
        let pixel = fb.pixel(0, 3);

        assert_eq!(0, pixel.b);
        assert_eq!(0, pixel.g);
        assert_eq!(255, pixel.r);
        assert_eq!(255, pixel.a);
    }

    #[test]
    fn clear_test() {
        let mut fb = Framebuffer::new(10, 10);
        fb.clear(Color::BLUE);

        let test_pixel = Pixel {
            b: 255,
            g: 0,
            r: 0,
            a: 255,
        };
        fb.pixels().iter().for_each(|p| assert_eq!(*p, test_pixel));
    }

    #[test]
    fn pixels_raw_test() {
        let mut fb = Framebuffer::new(2, 1);
        fb.set_pixel(0, 0, Color::RED);
        let raw = fb.pixels_raw();

        // First pixel should be RED in BGRA: [0, 0, 255, 255]
        assert_eq!(&raw[0..4], &[0, 0, 255, 255]);
    }

    #[test]
    fn pixel_at_different_positions() {
        let mut fb = Framebuffer::new(10, 10);

        // Test corners and middle
        fb.set_pixel(0, 0, Color::RED); // top-left
        fb.set_pixel(9, 0, Color::GREEN); // top-right
        fb.set_pixel(0, 9, Color::BLUE); // bottom-left
        fb.set_pixel(9, 9, Color::WHITE); // bottom-right
        fb.set_pixel(5, 5, Color::BLACK); // middle

        assert_eq!(
            fb.pixel(0, 0),
            Pixel {
                b: 0,
                g: 0,
                r: 255,
                a: 255
            }
        );
        assert_eq!(
            fb.pixel(9, 0),
            Pixel {
                b: 0,
                g: 255,
                r: 0,
                a: 255
            }
        );
        assert_eq!(
            fb.pixel(0, 9),
            Pixel {
                b: 255,
                g: 0,
                r: 0,
                a: 255
            }
        );
        assert_eq!(
            fb.pixel(9, 9),
            Pixel {
                b: 255,
                g: 255,
                r: 255,
                a: 255
            }
        );
        assert_eq!(
            fb.pixel(5, 5),
            Pixel {
                b: 0,
                g: 0,
                r: 0,
                a: 255
            }
        );
    }

    #[test]
    fn pixels_raw_length() {
        let fb = Framebuffer::new(100, 50);
        // 100 * 50 pixels * 4 bytes each = 20000 bytes
        assert_eq!(fb.pixels_raw().len(), 100 * 50 * 4);
    }

    #[test]
    fn clear_overwrites_existing() {
        let mut fb = Framebuffer::new(5, 5);
        fb.set_pixel(2, 2, Color::RED);
        fb.clear(Color::GREEN);

        // All pixels should be green, including the one we set to red
        let green = Pixel {
            b: 0,
            g: 255,
            r: 0,
            a: 255,
        };
        assert_eq!(fb.pixel(2, 2), green);
        assert_eq!(fb.pixel(0, 0), green);
    }

    #[test]
    fn default_pixel_is_transparent_black() {
        let fb = Framebuffer::new(1, 1);
        let pixel = fb.pixel(0, 0);

        assert_eq!(
            pixel,
            Pixel {
                b: 0,
                g: 0,
                r: 0,
                a: 0
            }
        );
    }
}
