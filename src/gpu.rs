use crate::mesh::*;
use wgpu::{util::DeviceExt, *};
pub struct Gpu {
    pub device: Device,
    queue: Queue,
    pipeline: RenderPipeline,
    shadow: RenderPipeline,
    globals: BindGroup,
    map: BindGroup,
    uniform: Buffer,
    depth: TextureView,
    light: TextureView,
    land: Batch,
    dynamic: Batch,
    pub format: TextureFormat,
}
struct Batch {
    v: Buffer,
    i: Buffer,
    len: u32,
}
impl Batch {
    fn new(d: &Device, m: &Mesh) -> Self {
        let buf = |contents, usage| {
            d.create_buffer_init(&util::BufferInitDescriptor {
                label: None,
                contents,
                usage: usage | BufferUsages::COPY_DST,
            })
        };
        Self {
            v: buf(bytemuck::cast_slice(&m.v), BufferUsages::VERTEX),
            i: buf(bytemuck::cast_slice(&m.i), BufferUsages::INDEX),
            len: m.i.len() as u32,
        }
    }
    fn draw<'a>(&'a self, r: &mut RenderPass<'a>, n: u32) {
        r.set_vertex_buffer(0, self.v.slice(..));
        r.set_index_buffer(self.i.slice(..), IndexFormat::Uint32);
        r.draw_indexed(0..n, 0, 0..1)
    }
}
pub fn texture(d: &Device, w: u32, h: u32, format: TextureFormat, usage: TextureUsages) -> Texture {
    d.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: usage | TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    })
}
fn depth(d: &Device, w: u32, h: u32) -> TextureView {
    texture(
        d,
        w,
        h,
        TextureFormat::Depth32Float,
        TextureUsages::TEXTURE_BINDING,
    )
    .create_view(&Default::default())
}
impl Gpu {
    pub async fn new(inst: &Instance, surface: Option<&Surface<'_>>, w: u32, h: u32) -> Self {
        let adapter = inst
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: surface,
                ..Default::default()
            })
            .await
            .expect("No compatible GPU");
        eprintln!("{:?}", adapter.get_info());
        let (device, queue) = adapter
            .request_device(
                &DeviceDescriptor {
                    required_limits: Limits::downlevel_defaults(),
                    ..Default::default()
                },
                None,
            )
            .await
            .unwrap();
        let d = &device;
        let format = surface
            .map(|s| {
                s.get_capabilities(&adapter)
                    .formats
                    .into_iter()
                    .find(|f| f.is_srgb())
                    .unwrap()
            })
            .unwrap_or(TextureFormat::Rgba8UnormSrgb);
        let module = d.create_shader_module(include_wgsl!("ocean.wgsl"));
        let uniform = d.create_buffer(&BufferDescriptor {
            size: 320,
            label: None,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = |types: &[BindingType]| {
            d.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: None,
                entries: &types
                    .iter()
                    .enumerate()
                    .map(|(i, ty)| BindGroupLayoutEntry {
                        binding: i as u32,
                        visibility: ShaderStages::VERTEX_FRAGMENT,
                        ty: *ty,
                        count: None,
                    })
                    .collect::<Vec<_>>(),
            })
        };
        let a = layout(&[BindingType::Buffer {
            ty: BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        }]);
        let b = layout(&[
            BindingType::Texture {
                sample_type: TextureSampleType::Depth,
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            BindingType::Sampler(SamplerBindingType::Comparison),
        ]);
        let light = depth(d, 2048, 2048);
        let sampler = d.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let globals = d.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &a,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let map = d.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &b,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&light),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });
        let pipeline = |is_shadow: bool| {
            let bindings = [&a, &b];
            let layout = d.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &bindings[..if is_shadow { 1 } else { 2 }],
                push_constant_ranges: &[],
            });
            let targets = [Some(ColorTargetState {
                format,
                blend: Some(BlendState::ALPHA_BLENDING),
                write_mask: ColorWrites::ALL,
            })];
            d.create_render_pipeline(&RenderPipelineDescriptor{label:None,layout:Some(&layout),vertex:VertexState{module:&module,entry_point:if is_shadow{"shadow"}else{"vs"},buffers:&[VertexBufferLayout{array_stride:std::mem::size_of::<Vertex>()as u64,step_mode:VertexStepMode::Vertex,attributes:&vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x3,3=>Float32]}]},fragment:(!is_shadow).then_some(FragmentState{module:&module,entry_point:"fs",targets:&targets}),primitive:Default::default(),depth_stencil:Some(DepthStencilState{format:TextureFormat::Depth32Float,depth_write_enabled:true,depth_compare:CompareFunction::LessEqual,stencil:Default::default(),bias:Default::default()}),multisample:Default::default(),multiview:None})
        };
        let land = Batch::new(d, &crate::world::landscape());
        let dynamic = Batch::new(
            d,
            &Mesh {
                v: vec![bytemuck::Zeroable::zeroed(); 150000],
                i: vec![0; 600000],
                ..Default::default()
            },
        );
        Self {
            pipeline: pipeline(false),
            shadow: pipeline(true),
            depth: depth(d, w, h),
            light,
            device,
            queue,
            uniform,
            globals,
            map,
            format,
            land,
            dynamic,
        }
    }
    pub fn resize(&mut self, s: &Surface, w: u32, h: u32) {
        self.depth = depth(&self.device, w, h);
        s.configure(
            &self.device,
            &SurfaceConfiguration {
                usage: TextureUsages::RENDER_ATTACHMENT,
                format: self.format,
                width: w,
                height: h,
                present_mode: PresentMode::Fifo,
                desired_maximum_frame_latency: 2,
                alpha_mode: CompositeAlphaMode::Auto,
                view_formats: vec![],
            },
        )
    }
    pub fn draw(&self, target: &TextureView, frame: &[f32], m: &Mesh, opaque: u32) {
        let mut enc = self.device.create_command_encoder(&Default::default());
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(frame));
        self.queue
            .write_buffer(&self.dynamic.v, 0, bytemuck::cast_slice(&m.v));
        self.queue
            .write_buffer(&self.dynamic.i, 0, bytemuck::cast_slice(&m.i));
        for sh in [true, false] {
            let colors = [Some(RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Color {
                        r: 0.001,
                        g: 0.055,
                        b: 0.087,
                        a: 1.,
                    }),
                    store: StoreOp::Store,
                },
            })];
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: if sh { &[] } else { &colors },
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: if sh { &self.light } else { &self.depth },
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(if sh { &self.shadow } else { &self.pipeline });
            pass.set_bind_group(0, &self.globals, &[]);
            if !sh {
                pass.set_bind_group(1, &self.map, &[])
            }
            self.land.draw(&mut pass, self.land.len);
            self.dynamic
                .draw(&mut pass, if sh { opaque } else { m.i.len() as u32 });
        }
        self.queue.submit([enc.finish()]);
    }
    pub fn capture(&self, t: &Texture, w: u32, h: u32, name: &str) {
        let buf = self.device.create_buffer(&BufferDescriptor {
            label: None,
            size: (w * h * 4) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            t.as_image_copy(),
            ImageCopyBuffer {
                buffer: &buf,
                layout: ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: None,
                },
            },
            t.size(),
        );
        self.queue.submit([e.finish()]);
        buf.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        self.device.poll(Maintain::Wait);
        let mut png = png::Encoder::new(std::fs::File::create(name).unwrap(), w, h);
        png.set_color(png::ColorType::Rgba);
        png.write_header()
            .unwrap()
            .write_image_data(&buf.slice(..).get_mapped_range())
            .unwrap();
    }
}
