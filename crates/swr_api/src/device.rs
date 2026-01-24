use swr_gpu::buffer::Buffer;
use swr_gpu::image::Image;
use swr_gpu::rasterizer::rasterize_triangle;

use crate::command::{Command, CommandBuffer};
use crate::image::{ImageCreateInfo, ImageId};

pub struct Device {
    buffers: Vec<Buffer>,
    images: Vec<Image>,
    current_color_target: Option<ImageId>,
}

impl Device {
    pub fn new() -> Self {
        Self {
            buffers: Vec::with_capacity(20),
            images: Vec::with_capacity(20),
            current_color_target: None,
        }
    }

    pub fn create_image(&mut self, info: &ImageCreateInfo) -> ImageId {
        let id = ImageId(self.images.len());
        self.images.push(Image::new(info.format, info.extent));
        id
    }

    pub fn submit(&mut self, command_buffer: &CommandBuffer) {
        for c in command_buffer.commands.iter() {
            match c {
                Command::BeginRendering { color_attachment } => {
                    self.current_color_target = Some(*color_attachment)
                }
                Command::Draw => {
                    let image = &mut self.images[self.current_color_target.unwrap().0];
                    let vertices = [(100.0, 100.0), (400.0, 100.0), (250.0, 400.0)];
                    let color = [255, 0, 0, 255];
                    rasterize_triangle(image, vertices, color);
                }
                Command::EndRendering => (),
            }
        }
    }

    pub fn get_image(&self, id: ImageId) -> &Image {
        &self.images[id.0]
    }

    fn _get_image_mut(&mut self, id: ImageId) -> &mut Image {
        &mut self.images[id.0]
    }
}
