//! The graphics card's side of the window.

use super::{MachineError, failed};
use rivet_screen::Look;
use rivet_screen::gpu::Renderer;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use wgpu::{CurrentSurfaceTexture, PresentMode, TextureFormat};
use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

/// A window's surface and what draws into it. Nothing that goes wrong while
/// drawing is allowed to end the game: a frame is skipped instead.
pub(super) struct Screen {
    instance: wgpu::Instance,
    display: OwnedDisplayHandle,
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    picture_size: (u32, u32),
    /// The surface must be configured again before its next use.
    outdated: bool,
    /// The device is gone, and everything made with it.
    lost: Arc<AtomicBool>,
    /// When to start over after a loss. The driver may need some time.
    retry: Instant,
}

const RETRY: Duration = Duration::from_secs(1);

impl Screen {
    /// A screen in `window` for pictures of `picture_size` pixels.
    pub(super) fn new(
        display: OwnedDisplayHandle,
        window: Arc<Window>,
        picture_size: (u32, u32),
    ) -> Result<Screen, MachineError> {
        let descriptor =
            wgpu::InstanceDescriptor::new_with_display_handle(Box::new(display.clone()));
        let instance = wgpu::Instance::new(descriptor);
        let surface = instance.create_surface(window.clone()).map_err(failed)?;
        let adapter = adapter(&instance, &surface)?;
        let (device, queue) = device(&adapter)?;
        let lost = Arc::new(AtomicBool::new(false));
        let flag = lost.clone();
        device.set_device_lost_callback(move |_, _| flag.store(true, Ordering::Relaxed));
        // The default handler panics.
        device.on_uncaptured_error(Arc::new(|error| eprintln!("graphics: {error}")));
        let config = config(&surface, &adapter, window.inner_size().into())?;
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let renderer = Renderer::new(&device, config.format, picture_size);
        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(failed(error));
        }
        Ok(Screen {
            instance,
            display,
            window,
            surface,
            device,
            queue,
            config,
            renderer,
            picture_size,
            outdated: true,
            lost,
            retry: Instant::now(),
        })
    }

    /// Shows `picture`, as RGBA bytes, if the window can be drawn to now.
    pub(super) fn draw(&mut self, picture: &[u8], look: Look) {
        if self.lost.load(Ordering::Relaxed) {
            self.rebuild();
            return;
        }
        let Some(window) = self.fit() else {
            return;
        };
        match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) => self.present(frame, window, picture, look),
            CurrentSurfaceTexture::Suboptimal(frame) => {
                self.present(frame, window, picture, look);
                self.outdated = true;
            }
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => {}
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Validation => {
                self.outdated = true;
            }
            CurrentSurfaceTexture::Lost => self.recreate_surface(),
        }
    }

    /// Makes the surface as large as the window and returns that size, or
    /// `None` while the window has none, as when minimised.
    fn fit(&mut self) -> Option<(u32, u32)> {
        let limit = self.device.limits().max_texture_dimension_2d;
        let inner = self.window.inner_size();
        let size = (inner.width.min(limit), inner.height.min(limit));
        if size.0 == 0 || size.1 == 0 {
            return None;
        }
        if self.outdated || size != (self.config.width, self.config.height) {
            (self.config.width, self.config.height) = size;
            if let Err(error) = self.configure() {
                // Asking such a surface for a frame would panic.
                eprintln!("graphics: {error}");
                self.lost.store(true, Ordering::Relaxed);
                self.retry = Instant::now() + RETRY;
                return None;
            }
            self.outdated = false;
        }
        Some(size)
    }

    fn configure(&self) -> Result<(), String> {
        let memory = self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let validation = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        self.surface.configure(&self.device, &self.config);
        for scope in [validation, memory] {
            if let Some(error) = pollster::block_on(scope.pop()) {
                return Err(error.to_string());
            }
        }
        // No scope sees this one, only the callback.
        if self.lost.load(Ordering::Relaxed) {
            return Err("the device was lost".to_owned());
        }
        Ok(())
    }

    fn present(&self, frame: wgpu::SurfaceTexture, window: (u32, u32), picture: &[u8], look: Look) {
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.renderer
            .draw(&self.device, &self.queue, &view, window, picture, look);
        self.window.pre_present_notify();
        self.queue.present(frame);
    }

    fn recreate_surface(&mut self) {
        match self.instance.create_surface(self.window.clone()) {
            Ok(surface) => {
                self.surface = surface;
                self.outdated = true;
            }
            Err(error) => eprintln!("graphics: {error}"),
        }
    }

    /// Starts over with a new device. Until that works the window keeps its
    /// last picture and the game goes on.
    fn rebuild(&mut self) {
        if Instant::now() < self.retry {
            return;
        }
        self.retry = Instant::now() + RETRY;
        match Screen::new(self.display.clone(), self.window.clone(), self.picture_size) {
            Ok(screen) => *self = screen,
            Err(error) => eprintln!("graphics: the device was lost; {error}"),
        }
    }
}

/// A graphics card that can draw to `surface`, or the system's software one.
fn adapter(
    instance: &wgpu::Instance,
    surface: &wgpu::Surface<'_>,
) -> Result<wgpu::Adapter, MachineError> {
    let request = |force_fallback_adapter| {
        let options = wgpu::RequestAdapterOptions {
            force_fallback_adapter,
            compatible_surface: Some(surface),
            ..wgpu::RequestAdapterOptions::default()
        };
        pollster::block_on(instance.request_adapter(&options))
    };
    request(false)
        .or_else(|_| request(true))
        .map_err(|error| failed(format!("no graphics adapter can draw here: {error}")))
}

fn device(adapter: &wgpu::Adapter) -> Result<(wgpu::Device, wgpu::Queue), MachineError> {
    let descriptor = wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
        ..wgpu::DeviceDescriptor::default()
    };
    pollster::block_on(adapter.request_device(&descriptor)).map_err(failed)
}

/// How the surface is set up; the size is at least 1 by 1.
fn config(
    surface: &wgpu::Surface<'_>,
    adapter: &wgpu::Adapter,
    (width, height): (u32, u32),
) -> Result<wgpu::SurfaceConfiguration, MachineError> {
    let unusable = || failed("the graphics adapter cannot draw to this window");
    let mut config = surface
        .get_default_config(adapter, width.max(1), height.max(1))
        .ok_or_else(unusable)?;
    let capabilities = surface.get_capabilities(adapter);
    config.format = format(&capabilities.formats).ok_or_else(unusable)?;
    config.present_mode = present_mode(&capabilities.present_modes);
    Ok(config)
}

/// The shader does its own gamma, so a format that does none is wanted.
fn format(offered: &[TextureFormat]) -> Option<TextureFormat> {
    let usual = |format: &&TextureFormat| {
        matches!(
            format,
            TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm
        )
    };
    offered
        .iter()
        .find(usual)
        .or_else(|| offered.iter().find(|f| **f == f.remove_srgb_suffix()))
        .or_else(|| offered.first())
        .copied()
}

/// `Pacer` times the frames, so presenting should not wait for the display,
/// whose rate may not be 60.
fn present_mode(offered: &[PresentMode]) -> PresentMode {
    [PresentMode::Mailbox, PresentMode::Immediate]
        .into_iter()
        .find(|mode| offered.contains(mode))
        .unwrap_or(PresentMode::Fifo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_without_gamma_and_modes_without_waiting_are_preferred() {
        use TextureFormat::{Bgra8Unorm, Bgra8UnormSrgb, Rgba16Float};
        let offered = [Bgra8UnormSrgb, Rgba16Float, Bgra8Unorm];
        assert_eq!(format(&offered), Some(Bgra8Unorm));
        assert_eq!(format(&offered[..2]), Some(Rgba16Float));
        assert_eq!(format(&offered[..1]), Some(Bgra8UnormSrgb));
        assert_eq!(format(&[]), None);
        let modes = [PresentMode::Fifo, PresentMode::Immediate];
        assert_eq!(present_mode(&modes), PresentMode::Immediate);
        assert_eq!(present_mode(&modes[..1]), PresentMode::Fifo);
    }
}
