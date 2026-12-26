use crate::mesh::*;
use wgpu::{util::DeviceExt, *};
pub const MAX_VERTICES: usize = 360_000;
pub const MAX_INDICES: usize = 1_600_000;
const HDR: TextureFormat = TextureFormat::Rgba16Float;
pub struct Gpu {
    finish: RenderPipeline,
    overlay: RenderPipeline,
    pub device: Device,
    queue: Queue,
    pipeline: RenderPipeline,
    shadow: RenderPipeline,
    globals: BindGroup,
    map: BindGroup,
    uniform: Buffer,
    scene: SceneTargets,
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
// winit reports physical pixels. Preserve the aspect ratio if a display spans
// more pixels than the adapter supports, and never allocate an empty attachment.
fn drawable(w: u32, h: u32, limit: u32) -> (u32, u32) {
    let scale = (limit as f64 / w.max(h).max(1) as f64).min(1.);
    let fit = |value: u32| ((value as f64 * scale).round() as u32).max(1);
    (fit(w), fit(h))
}
fn device_limits(supported: Limits) -> Limits {
    Limits::downlevel_defaults().using_resolution(supported)
}

struct SceneTargets {
    size: (u32, u32),
    samples: u32,
    color: Option<TextureView>,
    hdr: TextureView,
    source: BindGroup,
    depth: TextureView,
}
impl SceneTargets {
    fn new(d: &Device, w: u32, h: u32, finish: &RenderPipeline, samples: u32) -> Self {
        let size = drawable(w, h, d.limits().max_texture_dimension_2d);
        let attachment = |format| {
            d.create_texture(&TextureDescriptor {
                label: Some("Scene attachment"),
                size: Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: samples,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        let hdr = texture(d, size.0, size.1, HDR, TextureUsages::TEXTURE_BINDING)
            .create_view(&Default::default());
        let sampler = d.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let source = d.create_bind_group(&BindGroupDescriptor {
            label: Some("Resolved scene"),
            layout: &finish.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&hdr),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });
        Self {
            hdr,
            source,
            size,
            samples,
            color: (samples > 1).then(|| attachment(HDR)),
            depth: attachment(TextureFormat::Depth24Plus),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retina_and_resize() {
        let limits = device_limits(Limits {
            max_texture_dimension_2d: 16384,
            ..Limits::default()
        });
        for (w, h) in [(2560, 1440), (5120, 2880), (2880, 5120)] {
            assert_eq!(drawable(w, h, limits.max_texture_dimension_2d), (w, h));
        }
        assert_eq!(drawable(2560, 1440, 2048), (2048, 1152));
        assert_eq!(drawable(0, 0, 2048), (1, 1));
    }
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
                    required_limits: device_limits(adapter.limits()),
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
        let supports_msaa = |fmt| {
            adapter
                .get_texture_format_features(fmt)
                .flags
                .contains(TextureFormatFeatureFlags::MULTISAMPLE_X4)
        };
        let samples = if adapter
            .get_texture_format_features(HDR)
            .flags
            .contains(TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE)
            && supports_msaa(HDR)
            && supports_msaa(TextureFormat::Depth24Plus)
        {
            4
        } else {
            1
        };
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
            BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2Array,
                multisampled: false,
            },
            BindingType::Sampler(SamplerBindingType::Filtering),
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
        let materials = crate::materials::upload(d, &queue);
        let repeat = d.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..Default::default()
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
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::TextureView(&materials),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: BindingResource::Sampler(&repeat),
                },
            ],
        });
        let film = d.create_shader_module(include_wgsl!("finish.wgsl"));
        let finish = d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Underwater film"),
            layout: None,
            vertex: VertexState {
                module: &film,
                entry_point: "screen",
                buffers: &[],
            },
            fragment: Some(FragmentState {
                module: &film,
                entry_point: "develop",
                targets: &[Some(format.into())],
            }),
            depth_stencil: None,
            primitive: Default::default(),
            multisample: Default::default(),
            multiview: None,
        });
        let pipeline = |is_shadow: bool, ui: bool| {
            let bindings = [&a, &b];
            let layout = d.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &bindings[..if is_shadow || ui { 1 } else { 2 }],
                push_constant_ranges: &[],
            });
            let targets = [Some(ColorTargetState {
                format: if ui { format } else { HDR },
                blend: ui.then_some(BlendState::ALPHA_BLENDING),
                write_mask: ColorWrites::ALL,
            })];
            let attributes =
                vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x3,3=>Float32,4=>Float32x2];
            d.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(if is_shadow {
                    "Shadow"
                } else if ui {
                    "HUD"
                } else {
                    "Scene"
                }),
                layout: Some(&layout),
                vertex: VertexState {
                    module: &module,
                    entry_point: if is_shadow { "shadow" } else { "vs" },
                    buffers: &[VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &attributes,
                    }],
                },
                fragment: (!is_shadow).then_some(FragmentState {
                    module: &module,
                    entry_point: if ui { "ui" } else { "fs" },
                    targets: &targets,
                }),
                primitive: Default::default(),
                depth_stencil: (!ui).then_some(DepthStencilState {
                    format: if is_shadow {
                        TextureFormat::Depth32Float
                    } else {
                        TextureFormat::Depth24Plus
                    },
                    depth_write_enabled: true,
                    depth_compare: CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: MultisampleState {
                    count: if is_shadow || ui { 1 } else { samples },
                    ..Default::default()
                },
                multiview: None,
            })
        };
        let land = Batch::new(d, &crate::world::landscape());
        let dynamic = Batch::new(
            d,
            &Mesh {
                v: vec![bytemuck::Zeroable::zeroed(); MAX_VERTICES],
                i: vec![0; MAX_INDICES],
                ..Default::default()
            },
        );
        Self {
            pipeline: pipeline(false, false),
            overlay: pipeline(false, true),
            shadow: pipeline(true, false),
            scene: SceneTargets::new(d, w, h, &finish, samples),
            finish,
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
        if w == 0 || h == 0 {
            return;
        }
        let (w, h) = drawable(w, h, self.device.limits().max_texture_dimension_2d);
        if (w, h) != self.scene.size {
            self.scene = SceneTargets::new(&self.device, w, h, &self.finish, self.scene.samples);
        }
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
    pub fn size(&self) -> (u32, u32) {
        self.scene.size
    }
    pub fn draw_ui(&self, target: &TextureView, frame: &[f32], m: &Mesh) {
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(frame));
        self.queue
            .write_buffer(&self.dynamic.v, 0, bytemuck::cast_slice(&m.v));
        self.queue
            .write_buffer(&self.dynamic.i, 0, bytemuck::cast_slice(&m.i));
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("Operations"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.overlay);
            pass.set_bind_group(0, &self.globals, &[]);
            self.dynamic.draw(&mut pass, m.i.len() as u32);
        }
        self.queue.submit([enc.finish()]);
    }
    pub fn draw(&self, target: &TextureView, frame: &[f32], m: &Mesh, opaque: u32, land: bool) {
        let mut enc = self.device.create_command_encoder(&Default::default());
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(frame));
        self.queue
            .write_buffer(&self.dynamic.v, 0, bytemuck::cast_slice(&m.v));
        self.queue
            .write_buffer(&self.dynamic.i, 0, bytemuck::cast_slice(&m.i));
        let world =
            m.i.iter()
                .skip(opaque as usize)
                .position(|&index| m.v[index as usize].kind >= 10.)
                .map(|i| i + opaque as usize)
                .unwrap_or(m.i.len()) as u32;
        for sh in [true, false] {
            let colors = [Some(RenderPassColorAttachment {
                view: self.scene.color.as_ref().unwrap_or(&self.scene.hdr),
                resolve_target: self.scene.color.as_ref().map(|_| &self.scene.hdr),
                ops: Operations {
                    load: LoadOp::Clear(Color {
                        r: 0.001,
                        g: 0.055,
                        b: 0.087,
                        a: 90.,
                    }),
                    store: if self.scene.color.is_some() {
                        StoreOp::Discard
                    } else {
                        StoreOp::Store
                    },
                },
            })];
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: if sh { &[] } else { &colors },
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: if sh { &self.light } else { &self.scene.depth },
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: if sh { StoreOp::Store } else { StoreOp::Discard },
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
            if land {
                self.land.draw(&mut pass, self.land.len);
            }
            self.dynamic
                .draw(&mut pass, if sh { opaque } else { world });
        }
        {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("Film and HUD"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.finish);
            pass.set_bind_group(0, &self.scene.source, &[]);
            pass.draw(0..3, 0..1);
            if world < m.i.len() as u32 {
                pass.set_pipeline(&self.overlay);
                pass.set_bind_group(0, &self.globals, &[]);
                pass.set_vertex_buffer(0, self.dynamic.v.slice(..));
                pass.set_index_buffer(self.dynamic.i.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(world..m.i.len() as u32, 0, 0..1);
            }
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
