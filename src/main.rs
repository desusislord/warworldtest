mod warworld; // tells Rust the warworld/ folder exists

use std::time::Instant;
use crate::warworld::world::World;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowAttributes};
use wgpu::util::DeviceExt;

// ── Vertex ──────────────────────────────────────────────────────────────────
//
// A Vertex is one corner of a shape.
// It has a position (where it is in clip space) and a colour.
//
// #[repr(C)] — lay out memory in C order (no reordering by the compiler).
//              Required so the GPU can read it correctly.
// bytemuck::Pod — "Plain Old Data": safe to cast directly to raw bytes.
// bytemuck::Zeroable — safe to fill with zeros.

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3], // x, y, z — 12 bytes
    color: [f32; 3],    // r, g, b — 12 bytes
}                       // total: 24 bytes per vertex

impl Vertex {
    // desc() describes the layout of ONE Vertex to wgpu.
    // The GPU needs to know: how big is each vertex? Where is position? Where is color?
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            // How many bytes from one vertex to the next.
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress, // = 24

            // Vertex step mode: advance one vertex at a time (not one instance at a time).
            step_mode: wgpu::VertexStepMode::Vertex,

            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,                         // position starts at byte 0
                    shader_location: 0,                // = @location(0) in the shader
                    format: wgpu::VertexFormat::Float32x3, // 3 x f32
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress, // = 12
                    shader_location: 1,                // = @location(1) in the shader
                    format: wgpu::VertexFormat::Float32x3,
                },
            ],
        }
    }

    // instance_desc() describes the layout of the INSTANCE buffer.
    // Each instance is just a 3-float position offset — one per particle.
    fn instance_desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress, // = 12
            // Instance step mode: advance once per INSTANCE (once per particle),
            // not once per vertex. This is what makes instancing work.
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[wgpu::VertexAttribute {
                offset: 0,
                shader_location: 2,               // = @location(2) in the shader
                format: wgpu::VertexFormat::Float32x3,
            }],
        }
    }
}

// ── Shape definition ─────────────────────────────────────────────────────────
//
// VERTICES defines the shape of each object in LOCAL space.
// Local space means relative to the object's own centre.
// The instance_offset (particle position) is added on top of this in the shader.
//
// These are small values (0.05) so the triangles are small on screen.
// Try making them bigger or changing the positions to experiment.

const VERTICES: &[Vertex] = &[
    Vertex { position: [ 0.0,  0.05, 0.0], color: [1.0, 0.0, 0.0] }, // tip — red
    Vertex { position: [-0.05,-0.05, 0.0], color: [0.0, 1.0, 0.0] }, // bottom left — green
    Vertex { position: [ 0.05,-0.05, 0.0], color: [0.0, 0.0, 1.0] }, // bottom right — blue
];


pub struct State {
    // The drawable region of the window.
    surface: wgpu::Surface<'static>,

    // Your contract with the GPU. Used to create buffers, shaders, pipelines.
    device: wgpu::Device,

    // The job queue. You submit command buffers here.
    queue: wgpu::Queue,

    // Configuration for the surface (size, format, present mode).
    config: wgpu::SurfaceConfiguration,

    // Guard flag: do not try to render before the surface is ready.
    is_surface_configured: bool,

    // The compiled GPU program describing how to draw.
    render_pipeline: wgpu::RenderPipeline,

    // The OS window handle (shared ownership via Arc).
    pub window: Arc<Window>,

    // The physics simulation.
    world: World,

    // Used to calculate how much time has passed between frames.
    last_update: Instant,

    // GPU buffer holding the triangle shape (VERTICES array). Written once, never changes.
    vertex_buffer: wgpu::Buffer,

    // GPU buffer holding particle positions. Written EVERY frame.
    instance_buffer: wgpu::Buffer,
}

impl State {
    pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface = instance.create_surface(window.clone()).unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("Failed to find an appropriate GPU adapter!");

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: None,
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: Default::default(),
                    experimental_features: wgpu::ExperimentalFeatures::default(),
                    trace: wgpu::Trace::Off,
                },
            )
            .await?;

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let instance_data = vec![[0.0f32, 0.0f32, 0.0f32]; 10];
        let instance_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Instance Buffer"),
            contents: bytemuck::cast_slice(&instance_data),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let render_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::desc(), Vertex::instance_desc()],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        Ok(Self {
            surface,
            device,
            queue,
            config,
            is_surface_configured: true,
            render_pipeline,
            window,
            world: World::new(),
            last_update: Instant::now(),
            vertex_buffer,
            instance_buffer,
        })
    }

    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        if !self.is_surface_configured {
            return Ok(());
        }

        let instance_data: Vec<[f32; 3]> = self.world.particles
            .iter()
            .map(|p| [p.position.x, p.position.y, p.position.z])
            .collect();

        self.queue.write_buffer(
            &self.instance_buffer,
            0,
            bytemuck::cast_slice(&instance_data),
        );

        let output = self.surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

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
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
            render_pass.draw(0..VERTICES.len() as u32, 0..self.world.particles.len() as u32);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.is_surface_configured = true;
        }
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_update).as_secs_f32();
        self.last_update = now;

        self.world.update(dt);
    }
}

struct App {
    state: Option<State>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(event_loop.create_window(WindowAttributes::default()).unwrap());
        let state = pollster::block_on(State::new(window)).expect("Failed to create state");
        self.state = Some(state);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let state = match &mut self.state {
            Some(state) => state,
            None => return,
        };

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(physical_size) => {
                state.resize(physical_size.width, physical_size.height);
            }
            WindowEvent::RedrawRequested => {
                state.update();
                match state.render() {
                    Ok(_) => {}
                    Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                        let size = state.window.inner_size();
                        state.resize(size.width, size.height);
                    }
                    Err(e) => {
                        eprintln!("Unable to render: {:?}", e);
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop) {
        if let Some(state) = &self.state {
            state.window.request_redraw();
        }
    }
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let mut app = App { state: None };
    event_loop.run_app(&mut app).unwrap();
}