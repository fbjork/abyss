// Two array layers per surface. RGB + occlusion, then tangent normal + roughness.
// The maps are authored in display space and unpacked in ocean.wgsl.
use wgpu::*;
macro_rules! maps {
    ($id:literal) => {
        [
            include_bytes!(concat!("../assets/", $id, "_Diffuse.jpg")).as_slice(),
            include_bytes!(concat!("../assets/", $id, "_nor_gl.jpg")).as_slice(),
            include_bytes!(concat!("../assets/", $id, "_arm.jpg")).as_slice(),
        ]
    };
}
const SIDE: u32 = 1024;
pub fn upload(d: &Device, q: &Queue) -> TextureView {
    let sets = [
        maps!("coast_sand_03"),
        maps!("coast_sand_rocks_02"),
        maps!("rock_boulder_dry"),
        maps!("rusty_painted_metal"),
    ];
    let levels = SIDE.ilog2() + 1;
    let texture = d.create_texture(&TextureDescriptor {
        label: Some("Reef materials"),
        size: Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: (sets.len() * 2 + 2) as u32,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (id, images) in sets.into_iter().enumerate() {
        let [color, normal, arm] = images.map(|bytes| {
            jpeg_decoder::Decoder::new(bytes)
                .decode()
                .expect("Bundled RGB texture")
        });
        for (channel, src) in [color, normal].into_iter().enumerate() {
            let mut data = Vec::with_capacity((SIDE * SIDE * 4) as usize);
            for (rgb, aux) in src.chunks_exact(3).zip(arm.chunks_exact(3)) {
                data.extend_from_slice(rgb);
                data.push(aux[channel])
            }
            let mut size = SIDE;
            for mip_level in 0..levels {
                q.write_texture(
                    ImageCopyTexture {
                        texture: &texture,
                        mip_level,
                        origin: Origin3d {
                            x: 0,
                            y: 0,
                            z: (id * 2 + channel) as u32,
                        },
                        aspect: TextureAspect::All,
                    },
                    &data,
                    ImageDataLayout {
                        offset: 0,
                        bytes_per_row: Some(4 * size),
                        rows_per_image: None,
                    },
                    Extent3d {
                        width: size,
                        height: size,
                        depth_or_array_layers: 1,
                    },
                );
                let stride = size as usize * 4;
                size /= 2;
                for y in 0..size as usize {
                    for x in 0..size as usize {
                        for j in 0..4 {
                            let a = y * stride * 2 + x * 8 + j;
                            let sum = data[a] as u16
                                + data[a + 4] as u16
                                + data[a + stride] as u16
                                + data[a + stride + 4] as u16;
                            data[y * stride / 2 + x * 4 + j] = ((sum + 2) / 4) as u8;
                        }
                    }
                }
                data.truncate((4 * size * size) as usize)
            }
        }
    }
    // Pack the 2:1 Earth into two square layers, with clouds in alpha.
    let earth = jpeg_decoder::Decoder::new(&include_bytes!("../assets/earth_atmos_2048.jpg")[..])
        .decode()
        .unwrap();
    let mut decoder = png::Decoder::new(&include_bytes!("../assets/earth_clouds_1024.png")[..]);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut clouds = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut clouds).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    for half in 0..2 {
        let mut rgba = Vec::with_capacity(4 * 1024 * 1024);
        for y in 0..1024 {
            for x in half * 1024..(half + 1) * 1024 {
                let k = (y * 2048 + x) * 3;
                rgba.extend_from_slice(&earth[k..k + 3]);
                rgba.push(clouds[((y / 2) * 1024 + x / 2) * 4 + 3]);
            }
        }
        q.write_texture(
            ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: Origin3d {
                    x: 0,
                    y: 0,
                    z: 8 + half as u32,
                },
                aspect: TextureAspect::All,
            },
            &rgba,
            ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(SIDE * 4),
                rows_per_image: None,
            },
            Extent3d {
                width: SIDE,
                height: SIDE,
                depth_or_array_layers: 1,
            },
        );
    }
    texture.create_view(&Default::default())
}
