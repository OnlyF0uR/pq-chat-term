use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

mod chat;
mod renderer;
mod theme;

use chat::{ChatState, ChatUI};
use renderer::{RectRenderer, TextRenderer};

struct App {
    window: Option<Arc<Window>>,
    surface: Option<wgpu::Surface<'static>>,
    device: Option<wgpu::Device>,
    queue: Option<wgpu::Queue>,
    config: Option<wgpu::SurfaceConfiguration>,

    // Renderers
    rect_renderer: Option<RectRenderer>,
    text_renderer: Option<TextRenderer>,

    // UI state
    chat_ui: Option<ChatUI>,
    chat_state: ChatState,
}

impl App {
    fn new() -> Self {
        Self {
            window: None,
            surface: None,
            device: None,
            queue: None,
            config: None,
            rect_renderer: None,
            text_renderer: None,
            chat_ui: None,
            chat_state: ChatState::new("AGENT_USER".to_string()),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window_attributes = Window::default_attributes()
            .with_title("Secure Communication Terminal")
            .with_inner_size(winit::dpi::LogicalSize::new(1000, 700));

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        // Initialize wgpu
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(Arc::clone(&window)).unwrap();

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("Failed to find an appropriate adapter");

        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect("Failed to create device");

        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: caps.formats[0],
            width: size.width,
            height: size.height,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        // Initialize renderers
        let rect_renderer = RectRenderer::new(&device, config.format);
        let text_renderer = TextRenderer::new(&device, &queue, config.format);

        // Initialize chat UI
        let chat_ui = ChatUI::new(size.width as f32, size.height as f32);

        self.window = Some(window);
        self.surface = Some(surface);
        self.device = Some(device);
        self.queue = Some(queue);
        self.config = Some(config);
        self.rect_renderer = Some(rect_renderer);
        self.text_renderer = Some(text_renderer);
        self.chat_ui = Some(chat_ui);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let (Some(surface), Some(device), Some(config)) =
                    (&self.surface, &self.device, &mut self.config)
                {
                    config.width = new_size.width.max(1);
                    config.height = new_size.height.max(1);
                    surface.configure(device, config);

                    // Update UI size
                    if let Some(chat_ui) = &mut self.chat_ui {
                        chat_ui.resize(new_size.width as f32, new_size.height as f32);
                    }
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(key_code),
                        state: ElementState::Pressed,
                        ..
                    },
                ..
            } => {
                self.handle_keyboard_input(key_code);
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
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

impl App {
    fn handle_keyboard_input(&mut self, key_code: KeyCode) {
        match key_code {
            KeyCode::Enter => {
                self.chat_state.send_message();
            }
            KeyCode::Backspace => {
                self.chat_state.backspace();
            }
            KeyCode::Escape => {
                self.chat_state.input_text.clear();
            }
            KeyCode::Space => {
                self.chat_state.input_char(' ');
            }
            KeyCode::KeyA => self.chat_state.input_char('a'),
            KeyCode::KeyB => self.chat_state.input_char('b'),
            KeyCode::KeyC => self.chat_state.input_char('c'),
            KeyCode::KeyD => self.chat_state.input_char('d'),
            KeyCode::KeyE => self.chat_state.input_char('e'),
            KeyCode::KeyF => self.chat_state.input_char('f'),
            KeyCode::KeyG => self.chat_state.input_char('g'),
            KeyCode::KeyH => self.chat_state.input_char('h'),
            KeyCode::KeyI => self.chat_state.input_char('i'),
            KeyCode::KeyJ => self.chat_state.input_char('j'),
            KeyCode::KeyK => self.chat_state.input_char('k'),
            KeyCode::KeyL => self.chat_state.input_char('l'),
            KeyCode::KeyM => self.chat_state.input_char('m'),
            KeyCode::KeyN => self.chat_state.input_char('n'),
            KeyCode::KeyO => self.chat_state.input_char('o'),
            KeyCode::KeyP => self.chat_state.input_char('p'),
            KeyCode::KeyQ => self.chat_state.input_char('q'),
            KeyCode::KeyR => self.chat_state.input_char('r'),
            KeyCode::KeyS => self.chat_state.input_char('s'),
            KeyCode::KeyT => self.chat_state.input_char('t'),
            KeyCode::KeyU => self.chat_state.input_char('u'),
            KeyCode::KeyV => self.chat_state.input_char('v'),
            KeyCode::KeyW => self.chat_state.input_char('w'),
            KeyCode::KeyX => self.chat_state.input_char('x'),
            KeyCode::KeyY => self.chat_state.input_char('y'),
            KeyCode::KeyZ => self.chat_state.input_char('z'),
            KeyCode::Digit0 => self.chat_state.input_char('0'),
            KeyCode::Digit1 => self.chat_state.input_char('1'),
            KeyCode::Digit2 => self.chat_state.input_char('2'),
            KeyCode::Digit3 => self.chat_state.input_char('3'),
            KeyCode::Digit4 => self.chat_state.input_char('4'),
            KeyCode::Digit5 => self.chat_state.input_char('5'),
            KeyCode::Digit6 => self.chat_state.input_char('6'),
            KeyCode::Digit7 => self.chat_state.input_char('7'),
            KeyCode::Digit8 => self.chat_state.input_char('8'),
            KeyCode::Digit9 => self.chat_state.input_char('9'),
            KeyCode::Period => self.chat_state.input_char('.'),
            KeyCode::Comma => self.chat_state.input_char(','),
            KeyCode::Semicolon => self.chat_state.input_char(';'),
            KeyCode::Quote => self.chat_state.input_char('\''),
            KeyCode::Slash => self.chat_state.input_char('/'),
            KeyCode::Backslash => self.chat_state.input_char('\\'),
            KeyCode::BracketLeft => self.chat_state.input_char('['),
            KeyCode::BracketRight => self.chat_state.input_char(']'),
            KeyCode::Minus => self.chat_state.input_char('-'),
            KeyCode::Equal => self.chat_state.input_char('='),
            KeyCode::Backquote => self.chat_state.input_char('`'),
            _ => {}
        }
    }

    fn render(&mut self) {
        let (Some(surface), Some(device), Some(queue)) = (&self.surface, &self.device, &self.queue)
        else {
            return;
        };

        let (Some(rect_renderer), Some(text_renderer), Some(chat_ui)) = (
            &mut self.rect_renderer,
            &mut self.text_renderer,
            &self.chat_ui,
        ) else {
            return;
        };

        let frame = match surface.get_current_texture() {
            Ok(frame) => frame,
            Err(_) => {
                if let Some(config) = &self.config {
                    surface.configure(device, config);
                }
                return;
            }
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        // Build UI geometry
        chat_ui.render(&self.chat_state, rect_renderer, text_renderer);

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // Render rectangles first (background)
            rect_renderer.render(&mut render_pass, queue);

            // Render text on top
            text_renderer.render(&mut render_pass, queue);
        }

        queue.submit(std::iter::once(encoder.finish()));
        frame.present();
    }
}

pub fn run() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new();

    event_loop.run_app(&mut app).unwrap();
}
