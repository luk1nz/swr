use softbuffer::Surface;
use std::num::NonZeroU32;
use std::sync::Arc;
use swr::Command;
use swr_api::command::CommandBuffer;
use swr_api::device::Device;
use swr_api::image::{ImageCreateInfo, ImageId};
use swr_api::{Extent3D, Format, Type};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;

struct App {
    window: Option<Arc<Window>>,
    surface: Option<Surface<Arc<Window>, Arc<Window>>>,
    device: Device,
    color_target: Option<ImageId>,
}

impl App {
    fn new() -> Self {
        Self {
            window: None,
            surface: None,
            device: Device::new(),
            color_target: None,
        }
    }

    fn render(&mut self) {
        let Some(surface) = &mut self.surface else {
            return;
        };
        let Some(color_target) = self.color_target else {
            return;
        };

        // Record commands
        let mut cmd = CommandBuffer::new();
        cmd.begin();
        cmd.add(Command::BeginRendering {
            color_attachment: color_target,
        });
        cmd.add(Command::Draw);
        cmd.add(Command::EndRendering);
        cmd.end();

        // Execute
        self.device.submit(&cmd);

        // Copy to window
        let image = self.device.get_image(color_target);
        let mut buffer = surface.buffer_mut().unwrap();

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let pixel = image.get_pixel(x, y);
                let index = (y * WIDTH + x) as usize;
                // softbuffer wants 0RGB format
                buffer[index] =
                    ((pixel[0] as u32) << 16) | ((pixel[1] as u32) << 8) | (pixel[2] as u32);
            }
        }

        buffer.present().unwrap();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("SWR Triangle")
                        .with_inner_size(winit::dpi::PhysicalSize::new(WIDTH, HEIGHT))
                        .with_resizable(false),
                )
                .unwrap(),
        );

        let context = softbuffer::Context::new(window.clone()).unwrap();
        let mut surface = Surface::new(&context, window.clone()).unwrap();

        surface
            .resize(
                NonZeroU32::new(WIDTH).unwrap(),
                NonZeroU32::new(HEIGHT).unwrap(),
            )
            .unwrap();

        self.window = Some(window);
        self.surface = Some(surface);

        // Create render target
        self.color_target = Some(self.device.create_image(&ImageCreateInfo {
            extent: Extent3D {
                width: WIDTH,
                height: HEIGHT,
                depth: 0,
            },
            format: Format::RGBA8,
            img_type: Type::ThreeD,
        }));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.render();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new();
    event_loop.run_app(&mut app).unwrap();
}
