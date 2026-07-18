use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use crate::config;
#[derive(Default)]
pub struct App {
    window: Option<Window>,
    instance: Option<wgpu::Instance>,
}

impl ApplicationHandler for App {
    // Window creation must happen inside the resumed hook
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.instance = Option::from(wgpu::Instance::default());
        if self.window.is_none() {
            let window_attributes = Window::default_attributes()
                .with_title("Hello World!!").with_inner_size(LogicalSize::new(config::WINDOW_WIDTH, config::WINDOW_HEIGHT));

            if let Ok(window) = event_loop.create_window(window_attributes) {
                self.window = Some(window);
            }
        }
    }

    // Handle incoming window events here
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was clicked; exiting.");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                // If you have a renderer (wgpu/softbuffer), swap buffers here
                if let Some(window) = &self.window {
                    window.pre_present_notify();
                }
            }
            _ => (),
        }
    }
}
