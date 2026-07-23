mod app;
mod config;
mod state;

use winit::application::ApplicationHandler;
use winit::event_loop::{ControlFlow, EventLoop};


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = app::App::default();
    event_loop.run_app(&mut app)?;

    Ok(())
}