mod warworld;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowAttributes};

struct App
{
    window: Option<Window>,
}

impl ApplicationHandler for App
{

    fn resumed(&mut self, event_loop: &ActiveEventLoop)
    {

        let window = event_loop
            .create_window(WindowAttributes::default())
            .unwrap();

        self.window = Some(window);
    }

    fn window_event
    (
        &mut self,
        event_loop: &ActiveEventLoop,
        _id: winit::window::WindowId,
        event: WindowEvent,
    ) {

        match event
        {

            WindowEvent::CloseRequested => 
            {
                event_loop.exit();
            }

            _ => {}
        }
    }
}

fn main()
{
    env_logger::init();

    let event_loop = EventLoop::new().unwrap();

    let mut app = App { window: None };

    event_loop.run_app(&mut app).unwrap();
}