// Bitmap font text renderer for terminal-style text

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct TextVertex {
    position: [f32; 2],
    tex_coords: [f32; 2],
    color: [f32; 4],
}

impl TextVertex {
    const ATTRIBS: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];

    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<TextVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

pub struct TextRenderer {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    vertices: Vec<TextVertex>,
    indices: Vec<u16>,
    char_width: f32,
    char_height: f32,
}

impl TextRenderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        // Create a simple bitmap font texture (8x16 monospace ASCII)
        let font_texture = Self::create_font_texture(device, queue);

        let texture_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Text Bind Group Layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let texture_view = font_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Text Bind Group"),
            layout: &texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Text Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/text.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Text Pipeline Layout"),
            bind_group_layouts: &[&texture_bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Text Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[TextVertex::desc()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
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
            multiview: None,
            cache: None,
        });

        let max_chars = 4096;
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Text Vertex Buffer"),
            size: (max_chars * 4 * std::mem::size_of::<TextVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Text Index Buffer"),
            size: (max_chars * 6 * std::mem::size_of::<u16>()) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipeline,
            bind_group,
            vertex_buffer,
            index_buffer,
            vertices: Vec::new(),
            indices: Vec::new(),
            char_width: 8.0,
            char_height: 16.0,
        }
    }

    fn create_font_texture(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::Texture {
        // Create a simple 8x16 monospace font texture
        // Layout: 16 rows x 16 columns = 256 characters
        let texture_size = wgpu::Extent3d {
            width: 128,  // 16 chars * 8 pixels
            height: 256, // 16 rows * 16 pixels
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Font Texture"),
            size: texture_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        // Generate simple bitmap font data
        let mut font_data = vec![0u8; (128 * 256) as usize];
        Self::generate_font_data(&mut font_data);

        queue.write_texture(
            texture.as_image_copy(),
            &font_data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(128),
                rows_per_image: Some(256),
            },
            texture_size,
        );

        texture
    }

    fn generate_font_data(data: &mut [u8]) {
        // Generate a readable 8x16 bitmap font with actual character shapes

        // Helper function to draw a character pattern
        fn draw_char_inner(data: &mut [u8], ascii: u8, pattern: &[u8]) {
            let row = (ascii / 16) as usize;
            let col = (ascii % 16) as usize;
            let base_x = col * 8;
            let base_y = row * 16;

            for y in 0..16 {
                let line = if y < pattern.len() { pattern[y] } else { 0 };
                for x in 0..8 {
                    let idx = (base_y + y) * 128 + (base_x + x);
                    let bit = (line >> (7 - x)) & 1;
                    data[idx] = if bit == 1 { 255 } else { 0 };
                }
            }
        }

        // Space
        draw_char_inner(data, 32, &[0; 16]);

        // Numbers 0-9
        draw_char_inner(
            data,
            48,
            &[
                0x3C, 0x66, 0x66, 0x6E, 0x76, 0x66, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 0
        draw_char_inner(
            data,
            49,
            &[
                0x18, 0x38, 0x18, 0x18, 0x18, 0x18, 0x18, 0x7E, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 1
        draw_char_inner(
            data,
            50,
            &[
                0x3C, 0x66, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x7E, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 2
        draw_char_inner(
            data,
            51,
            &[
                0x3C, 0x66, 0x06, 0x1C, 0x06, 0x06, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 3
        draw_char_inner(
            data,
            52,
            &[
                0x0C, 0x1C, 0x2C, 0x4C, 0x7E, 0x0C, 0x0C, 0x0C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 4
        draw_char_inner(
            data,
            53,
            &[
                0x7E, 0x60, 0x60, 0x7C, 0x06, 0x06, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 5
        draw_char_inner(
            data,
            54,
            &[
                0x3C, 0x60, 0x60, 0x7C, 0x66, 0x66, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 6
        draw_char_inner(
            data,
            55,
            &[
                0x7E, 0x06, 0x0C, 0x18, 0x18, 0x18, 0x18, 0x18, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 7
        draw_char_inner(
            data,
            56,
            &[
                0x3C, 0x66, 0x66, 0x3C, 0x66, 0x66, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 8
        draw_char_inner(
            data,
            57,
            &[
                0x3C, 0x66, 0x66, 0x66, 0x3E, 0x06, 0x06, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // 9

        // Uppercase A-Z
        draw_char_inner(
            data,
            65,
            &[
                0x18, 0x3C, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x66, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // A
        draw_char_inner(
            data,
            66,
            &[
                0x7C, 0x66, 0x66, 0x7C, 0x66, 0x66, 0x66, 0x7C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // B
        draw_char_inner(
            data,
            67,
            &[
                0x3C, 0x66, 0x60, 0x60, 0x60, 0x60, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // C
        draw_char_inner(
            data,
            68,
            &[
                0x78, 0x6C, 0x66, 0x66, 0x66, 0x66, 0x6C, 0x78, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // D
        draw_char_inner(
            data,
            69,
            &[
                0x7E, 0x60, 0x60, 0x7C, 0x60, 0x60, 0x60, 0x7E, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // E
        draw_char_inner(
            data,
            70,
            &[
                0x7E, 0x60, 0x60, 0x7C, 0x60, 0x60, 0x60, 0x60, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // F
        draw_char_inner(
            data,
            71,
            &[
                0x3C, 0x66, 0x60, 0x60, 0x6E, 0x66, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // G
        draw_char_inner(
            data,
            72,
            &[
                0x66, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x66, 0x66, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // H
        draw_char_inner(
            data,
            73,
            &[
                0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x7E, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // I
        draw_char_inner(
            data,
            74,
            &[
                0x06, 0x06, 0x06, 0x06, 0x06, 0x66, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // J
        draw_char_inner(
            data,
            75,
            &[
                0x66, 0x6C, 0x78, 0x70, 0x78, 0x6C, 0x66, 0x66, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // K
        draw_char_inner(
            data,
            76,
            &[
                0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x7E, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // L
        draw_char_inner(
            data,
            77,
            &[
                0x63, 0x77, 0x7F, 0x6B, 0x63, 0x63, 0x63, 0x63, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // M
        draw_char_inner(
            data,
            78,
            &[
                0x66, 0x76, 0x7E, 0x7E, 0x6E, 0x66, 0x66, 0x66, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // N
        draw_char_inner(
            data,
            79,
            &[
                0x3C, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // O
        draw_char_inner(
            data,
            80,
            &[
                0x7C, 0x66, 0x66, 0x7C, 0x60, 0x60, 0x60, 0x60, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // P
        draw_char_inner(
            data,
            81,
            &[
                0x3C, 0x66, 0x66, 0x66, 0x66, 0x6A, 0x6C, 0x36, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // Q
        draw_char_inner(
            data,
            82,
            &[
                0x7C, 0x66, 0x66, 0x7C, 0x78, 0x6C, 0x66, 0x66, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // R
        draw_char_inner(
            data,
            83,
            &[
                0x3C, 0x66, 0x60, 0x3C, 0x06, 0x06, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // S
        draw_char_inner(
            data,
            84,
            &[
                0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // T
        draw_char_inner(
            data,
            85,
            &[
                0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // U
        draw_char_inner(
            data,
            86,
            &[
                0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x18, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // V
        draw_char_inner(
            data,
            87,
            &[
                0x63, 0x63, 0x63, 0x6B, 0x6B, 0x7F, 0x77, 0x63, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // W
        draw_char_inner(
            data,
            88,
            &[
                0x66, 0x66, 0x3C, 0x18, 0x3C, 0x66, 0x66, 0x66, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // X
        draw_char_inner(
            data,
            89,
            &[
                0x66, 0x66, 0x66, 0x3C, 0x18, 0x18, 0x18, 0x18, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // Y
        draw_char_inner(
            data,
            90,
            &[
                0x7E, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x60, 0x7E, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // Z

        // Lowercase a-z (same as uppercase for simplicity)
        for i in 0..26 {
            let upper = 65 + i;
            let lower = 97 + i;
            let row_u = (upper / 16) as usize;
            let col_u = (upper % 16) as usize;
            let row_l = (lower / 16) as usize;
            let col_l = (lower % 16) as usize;

            for y in 0..16 {
                for x in 0..8 {
                    let src_idx = (row_u * 16 + y) * 128 + (col_u * 8 + x);
                    let dst_idx = (row_l * 16 + y) * 128 + (col_l * 8 + x);
                    data[dst_idx] = data[src_idx];
                }
            }
        }

        // Common punctuation
        draw_char_inner(
            data,
            33,
            &[
                0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // !
        draw_char_inner(
            data,
            44,
            &[
                0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x30, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // ,
        draw_char_inner(
            data,
            46,
            &[
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // .
        draw_char_inner(
            data,
            58,
            &[
                0x00, 0x00, 0x18, 0x00, 0x00, 0x18, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // :
        draw_char_inner(
            data,
            59,
            &[
                0x00, 0x00, 0x18, 0x00, 0x00, 0x18, 0x18, 0x30, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // ;
        draw_char_inner(
            data,
            45,
            &[
                0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // -
        draw_char_inner(
            data,
            61,
            &[
                0x00, 0x00, 0x7E, 0x00, 0x7E, 0x00, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // =
        draw_char_inner(
            data,
            47,
            &[
                0x00, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // /
        draw_char_inner(
            data,
            92,
            &[
                0x00, 0x60, 0x30, 0x18, 0x0C, 0x06, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // \
        draw_char_inner(
            data,
            91,
            &[
                0x3C, 0x30, 0x30, 0x30, 0x30, 0x30, 0x3C, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // [
        draw_char_inner(
            data,
            93,
            &[
                0x3C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x3C, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // ]
        draw_char_inner(
            data,
            62,
            &[
                0x30, 0x18, 0x0C, 0x06, 0x0C, 0x18, 0x30, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // >
        draw_char_inner(
            data,
            60,
            &[
                0x06, 0x0C, 0x18, 0x30, 0x18, 0x0C, 0x06, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // <
        draw_char_inner(
            data,
            95,
            &[
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // _
        draw_char_inner(
            data,
            124,
            &[
                0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ); // |
    }

    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
    }

    pub fn add_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        screen_width: f32,
        screen_height: f32,
        color: [f32; 4],
    ) {
        let mut cursor_x = x;
        let cursor_y = y;

        for ch in text.chars() {
            if ch == '\n' {
                continue; // Handle newlines elsewhere
            }

            let ascii = ch as u8;
            if ascii < 32 || ascii >= 127 {
                cursor_x += self.char_width;
                continue;
            }

            self.add_char(
                ascii,
                cursor_x,
                cursor_y,
                screen_width,
                screen_height,
                color,
            );
            cursor_x += self.char_width;
        }
    }

    fn add_char(
        &mut self,
        ascii: u8,
        x: f32,
        y: f32,
        screen_width: f32,
        screen_height: f32,
        color: [f32; 4],
    ) {
        let base_index = self.vertices.len() as u16;

        // Normalize pixel coordinates to 0-1 space
        let norm_x = x / screen_width;
        let norm_y = y / screen_height;
        let norm_w = self.char_width / screen_width;
        let norm_h = self.char_height / screen_height;

        // Calculate texture coordinates
        let char_col = (ascii % 16) as f32;
        let char_row = (ascii / 16) as f32;
        let tex_x = char_col / 16.0;
        let tex_y = char_row / 16.0;
        let tex_w = 1.0 / 16.0;
        let tex_h = 1.0 / 16.0;

        // Add vertices for character quad
        self.vertices.push(TextVertex {
            position: [norm_x, norm_y],
            tex_coords: [tex_x, tex_y],
            color,
        });
        self.vertices.push(TextVertex {
            position: [norm_x + norm_w, norm_y],
            tex_coords: [tex_x + tex_w, tex_y],
            color,
        });
        self.vertices.push(TextVertex {
            position: [norm_x + norm_w, norm_y + norm_h],
            tex_coords: [tex_x + tex_w, tex_y + tex_h],
            color,
        });
        self.vertices.push(TextVertex {
            position: [norm_x, norm_y + norm_h],
            tex_coords: [tex_x, tex_y + tex_h],
            color,
        });

        // Add indices
        self.indices.extend_from_slice(&[
            base_index,
            base_index + 1,
            base_index + 2,
            base_index,
            base_index + 2,
            base_index + 3,
        ]);
    }

    pub fn measure_text(&self, text: &str) -> (f32, f32) {
        let width = text.len() as f32 * self.char_width;
        (width, self.char_height)
    }

    pub fn render<'a>(&'a self, render_pass: &mut wgpu::RenderPass<'a>, queue: &wgpu::Queue) {
        if self.vertices.is_empty() {
            return;
        }

        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&self.vertices));
        queue.write_buffer(&self.index_buffer, 0, bytemuck::cast_slice(&self.indices));

        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, &self.bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        render_pass.draw_indexed(0..self.indices.len() as u32, 0, 0..1);
    }
}
