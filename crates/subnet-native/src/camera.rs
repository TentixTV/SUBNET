//! The webcam: lists cameras and streams frames into the app while it is on.
//! Pictures stay on this PC; sending them to others comes with the network.

#[cfg(not(windows))]
use crate::lang::tr;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

pub struct Frame {
    pub w: u32,
    pub h: u32,
    pub rgb: Vec<u8>,
}

/// Names of the cameras Windows knows about.
#[cfg(windows)]
pub fn list() -> Vec<String> {
    use nokhwa::utils::ApiBackend;
    nokhwa::query(ApiBackend::MediaFoundation).map(|l| l.iter().map(|c| c.human_name()).collect()).unwrap_or_default()
}

#[cfg(not(windows))]
pub fn list() -> Vec<String> {
    Vec::new()
}

/// A running camera; dropping it stops the stream.
pub struct Stream {
    stop: Arc<AtomicBool>,
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Starts camera `index`; every frame goes to `on_frame`, a failure to `on_error` once.
#[cfg(windows)]
pub fn start(index: u32, on_frame: impl Fn(Frame) + Send + 'static, on_error: impl FnOnce(String) + Send + 'static) -> Stream {
    use nokhwa::{
        pixel_format::RgbFormat,
        utils::{CameraIndex, RequestedFormat, RequestedFormatType},
        Camera,
    };
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    std::thread::spawn(move || {
        let format = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
        let mut cam = match Camera::new(CameraIndex::Index(index), format) {
            Ok(c) => c,
            Err(e) => return on_error(e.to_string()),
        };
        if let Err(e) = cam.open_stream() {
            return on_error(e.to_string());
        }
        let mut last = std::time::Instant::now() - std::time::Duration::from_secs(1);
        while !flag.load(Ordering::Relaxed) {
            let Ok(buf) = cam.frame() else { break };
            // about 24 pictures a second is plenty for a preview
            if last.elapsed() < std::time::Duration::from_millis(40) {
                continue;
            }
            last = std::time::Instant::now();
            if let Ok(img) = buf.decode_image::<RgbFormat>() {
                let (w, h) = img.dimensions();
                on_frame(Frame { w, h, rgb: img.into_raw() });
            }
        }
        let _ = cam.stop_stream();
    });
    Stream { stop }
}

#[cfg(not(windows))]
pub fn start(_index: u32, _on_frame: impl Fn(Frame) + Send + 'static, on_error: impl FnOnce(String) + Send + 'static) -> Stream {
    on_error(tr("Keine Kamera").into());
    Stream { stop: Arc::new(AtomicBool::new(true)) }
}
