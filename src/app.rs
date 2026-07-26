use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};
use futures::executor::block_on;


use crate::config;
#[derive(Default)]
pub struct App {
    window: Option<Arc<Window>>,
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
                self.window = Option::from(Arc::new(window));
            }
            self.instance= Option::from(wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends: wgpu::Backends::VULKAN,
                flags: Default::default(),
                memory_budget_thresholds: Default::default(),
                backend_options: Default::default(),
                display: None,
            }));
            let surface = self.instance.as_mut().unwrap().create_surface(self.window.clone().unwrap());
            let adapter = block_on(self.instance.as_mut().unwrap().request_adapter(&wgpu::RequestAdapterOptions {
                power_preference :wgpu::PowerPreference::default(),
                compatible_surface:Some(&surface.unwrap()),
                force_fallback_adapter:false,
                apply_limit_buckets:true,

            }));
            let (device, queue) = block_on(adapter.expect("REASON")
                .request_device(&wgpu::DeviceDescriptor {
                    label: None,
                    required_features: wgpu::Features::empty(),
                    experimental_features: wgpu::ExperimentalFeatures::disabled(),
                    // WebGL doesn't support all of wgpu's features, so if
                    // we're building for the web we'll have to disable some.
                    required_limits: if cfg!(target_arch = "wasm32") {
                        wgpu::Limits::downlevel_webgl2_defaults()
                    } else {
                        wgpu::Limits::default()
                    },
                    memory_hints: Default::default(),
                    trace: wgpu::Trace::Off,
                })).unwrap();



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
