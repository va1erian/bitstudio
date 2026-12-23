//! What the shader draws, read back from the graphics card. No window opens.
#![cfg(feature = "gpu")]

use rivet_screen::Look;
use rivet_screen::gpu::Renderer;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Any graphics card, or the system's software one.
fn device() -> (wgpu::Device, wgpu::Queue) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = |force_fallback_adapter| {
        let options = wgpu::RequestAdapterOptions {
            force_fallback_adapter,
            ..wgpu::RequestAdapterOptions::default()
        };
        pollster::block_on(instance.request_adapter(&options))
    };
    let adapter = adapter(false).or_else(|_| adapter(true)).expect("a card");
    let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
    let descriptor = wgpu::DeviceDescriptor {
        required_limits: limits,
        ..wgpu::DeviceDescriptor::default()
    };
    pollster::block_on(adapter.request_device(&descriptor)).expect("a device")
}

/// Draws a picture in a window of `window` pixels and returns its RGBA bytes.
fn draw(picture: &[u8], size: (u32, u32), window: (u32, u32), look: Look) -> Vec<u8> {
    let (device, queue) = device();
    let extent = wgpu::Extent3d {
        width: window.0,
        height: window.1,
        depth_or_array_layers: 1,
    };
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let renderer = Renderer::new(&device, FORMAT, size);
    renderer.draw(&device, &queue, &view, window, picture, look);

    let row = (window.0 * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * window.1),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
        },
        extent,
    );
    queue.submit([encoder.finish()]);
    buffer.map_async(wgpu::MapMode::Read, .., |result| result.expect("mapped"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("it finishes");
    let bytes = buffer.get_mapped_range(..).expect("mapped").to_vec();
    let rows = bytes.chunks(row as usize);
    rows.flat_map(|r| &r[..window.0 as usize * 4])
        .copied()
        .collect()
}

const PLAIN: Look = Look {
    crt: false,
    whole: true,
};
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

#[test]
fn whole_factors_keep_pixels_exact() {
    // Red over green, three times as large, in a window with a border.
    let drawn = draw(&[RED, GREEN].concat(), (1, 2), (5, 7), PLAIN);
    let pixel = |x: usize, y: usize| drawn[(y * 5 + x) * 4..][..4].to_vec();
    for y in 0..7 {
        for x in 0..5 {
            let row = [RED, RED, RED, GREEN, GREEN, GREEN, BLACK][y];
            let wanted = if x == 0 || x == 4 { BLACK } else { row };
            assert_eq!(pixel(x, y), wanted, "at {x}, {y}");
        }
    }
}

#[test]
fn other_factors_blend_only_the_borders_of_pixels() {
    let look = Look {
        whole: false,
        ..PLAIN
    };
    let drawn = draw(&[RED, GREEN].concat(), (2, 1), (5, 2), look);
    // 4 by 2 is the largest that fits a height of 2.
    assert_eq!(drawn[..4], RED);
    let drawn = draw(&[RED, GREEN].concat(), (2, 1), (5, 3), look);
    let row: Vec<&[u8]> = drawn[..20].chunks(4).collect();
    assert_eq!((row[0], row[1]), (&RED[..], &RED[..]));
    assert_eq!((row[3], row[4]), (&GREEN[..], &GREEN[..]));
    assert!(row[2][0] > 100 && row[2][1] > 100, "{row:?}");
}

#[test]
fn the_television_has_lines_and_keeps_the_brightness() {
    let grey = [128, 128, 128, 255].repeat(64 * 48);
    let drawn = draw(&grey, (64, 48), (256, 192), Look::default());
    let at = |x: usize, y: usize| f64::from(drawn[(y * 256 + x) * 4 + 1]);
    let row = |y: usize| (116..128).map(|x| at(x, y)).sum::<f64>() / 12.0;
    let rows: Vec<f64> = (92..100).map(row).collect();
    let most = rows.iter().fold(0.0, |a: f64, b| a.max(*b));
    let least = rows.iter().fold(255.0, |a: f64, b| a.min(*b));
    assert!(most - least > 15.0, "no lines: {rows:?}");
    let average = rows.iter().sum::<f64>() / 8.0;
    assert!((100.0..150.0).contains(&average), "brightness {average}");
    assert_eq!(drawn[..4], BLACK, "the corners are round");
}
