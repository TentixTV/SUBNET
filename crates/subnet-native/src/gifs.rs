//! GIFs: search, a small disk cache and frame decoding, so GIFs move in the
//! picker and in the chat. Decoding runs on a worker thread; the frames are
//! turned into images on the UI thread.

use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::PathBuf,
    time::Duration,
};

use slint::{Rgba8Pixel, SharedPixelBuffer};

/// Longest side a GIF is decoded to, and the most frames kept.
const MAX_SIDE: u32 = 320;
const MAX_FRAMES: usize = 48;

pub struct Decoded {
    pub frames: Vec<SharedPixelBuffer<Rgba8Pixel>>,
    pub frame_ms: u32,
}

pub struct Hit {
    /// What gets sent into the chat.
    pub url: String,
    /// The small version for the picker.
    pub preview: String,
}

/// The search key: baked in at build time, or read from the key folder.
pub fn key() -> Option<String> {
    if let Some(k) = option_env!("SUBNET_GIF_KEY") {
        if !k.trim().is_empty() {
            return Some(k.trim().to_string());
        }
    }
    let home = std::env::var_os("USERPROFILE")?;
    let k = fs::read_to_string(PathBuf::from(home).join(".subnet").join("keys").join("gif.key")).ok()?;
    let k = k.trim().to_string();
    (!k.is_empty()).then_some(k)
}

/// True when a message is nothing but a link to a GIF.
pub fn is_gif_message(text: &str) -> bool {
    let t = text.trim();
    if t.contains(char::is_whitespace) || !t.starts_with("https://") {
        return false;
    }
    let path = t.split(['?', '#']).next().unwrap_or("").to_lowercase();
    path.ends_with(".gif")
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .http_status_as_error(false)
        .build()
        .into()
}

fn cache_dir() -> PathBuf {
    let base = std::env::var_os("SUBNET_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("net.subnet.desktop")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("gif-cache")
}

/// Searches GIFs. An empty query shows what is popular right now.
pub fn search(query: &str, customer: &str) -> Result<Vec<Hit>, String> {
    let q = query.trim();
    let Some(key) = key() else {
        // no own key: the SUBNET server searches for us
        let mut req = agent().get(&format!("{}/v1/gifs", crate::net::base())).query("c", customer);
        if !q.is_empty() {
            req = req.query("q", q);
        }
        let mut res = req.header("User-Agent", "SUBNET").call().map_err(|_| "offline")?;
        if res.status().as_u16() == 503 {
            return Err("no_key".into());
        }
        if !res.status().is_success() {
            return Err("failed".into());
        }
        let body = res.body_mut().read_to_string().map_err(|_| "failed")?;
        let json: serde_json::Value = serde_json::from_str(&body).map_err(|_| "failed")?;
        let items = json["data"]["data"].as_array().or_else(|| json["data"].as_array()).or_else(|| json["results"].as_array()).cloned().unwrap_or_default();
        return Ok(items.iter().filter_map(hit).collect());
    };
    let url = if q.is_empty() {
        format!("https://api.klipy.com/api/v1/{key}/gifs/trending")
    } else {
        format!("https://api.klipy.com/api/v1/{key}/gifs/search")
    };
    let mut req = agent().get(&url).query("per_page", "24").query("customer_id", customer).query("content_filter", "medium").query("locale", "de");
    if !q.is_empty() {
        req = req.query("q", q);
    }
    let mut res = req.header("User-Agent", "SUBNET").call().map_err(|_| "offline")?;
    if !res.status().is_success() {
        return Err("failed".into());
    }
    let body = res.body_mut().read_to_string().map_err(|_| "failed")?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|_| "failed")?;
    let items = json["data"]["data"].as_array().or_else(|| json["data"].as_array()).or_else(|| json["results"].as_array()).cloned().unwrap_or_default();
    Ok(items.iter().filter_map(hit).collect())
}

/// Picks the GIF links out of one result, whatever the exact nesting.
fn hit(item: &serde_json::Value) -> Option<Hit> {
    let files = item.get("file").or_else(|| item.get("files")).or_else(|| item.get("media_formats"))?;
    let at = |size: &str| -> Option<String> {
        let s = files.get(size)?;
        s.get("gif").and_then(|g| g.get("url")).or_else(|| s.get("url")).and_then(|u| u.as_str()).map(str::to_string)
    };
    let url = at("md").or_else(|| at("sm")).or_else(|| at("gif")).or_else(|| at("hd"))?;
    let preview = at("xs").or_else(|| at("sm")).or_else(|| at("tinygif")).or_else(|| at("nanogif")).unwrap_or_else(|| url.clone());
    Some(Hit { url, preview })
}

/// Fetches a GIF into the cache (or takes it from there) and decodes it.
pub fn load(url: &str) -> Option<Decoded> {
    decode(&bytes(url)?)
}

/// The GIF file itself, from the cache or downloaded once.
pub fn bytes(url: &str) -> Option<Vec<u8>> {
    let mut h = DefaultHasher::new();
    url.hash(&mut h);
    let dir = cache_dir();
    let path = dir.join(format!("{:016x}.gif", h.finish()));
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(_) => {
            let mut res = agent().get(url).header("User-Agent", "SUBNET").call().ok()?;
            if !res.status().is_success() {
                return None;
            }
            let b = res.body_mut().with_config().limit(12 * 1024 * 1024).read_to_vec().ok()?;
            let _ = fs::create_dir_all(&dir);
            let _ = fs::write(&path, &b);
            b
        }
    };
    Some(bytes)
}

/// Turns GIF bytes into full frames, scaled down and thinned out if needed.
/// The first picture of a GIF as a PNG.
pub fn still_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let d = decode(bytes)?;
    let f = d.frames.first()?;
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, f.width(), f.height());
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().ok()?.write_image_data(f.as_bytes()).ok()?;
    Some(out)
}

pub fn decode(bytes: &[u8]) -> Option<Decoded> {
    let mut opts = gif::DecodeOptions::new();
    opts.set_color_output(gif::ColorOutput::RGBA);
    let mut dec = opts.read_info(bytes).ok()?;
    let (w, h) = (dec.width() as usize, dec.height() as usize);
    if w == 0 || h == 0 {
        return None;
    }
    let mut canvas = vec![0u8; w * h * 4];
    let mut raw: Vec<Vec<u8>> = Vec::new();
    let mut delays = 0u32;
    while let Some(f) = dec.read_next_frame().ok().flatten() {
        let before = if f.dispose == gif::DisposalMethod::Previous { Some(canvas.clone()) } else { None };
        let (fx, fy, fw, fh) = (f.left as usize, f.top as usize, f.width as usize, f.height as usize);
        for y in 0..fh {
            for x in 0..fw {
                let (cx, cy) = (fx + x, fy + y);
                if cx >= w || cy >= h {
                    continue;
                }
                let s = (y * fw + x) * 4;
                if f.buffer[s + 3] == 0 {
                    continue;
                }
                let d = (cy * w + cx) * 4;
                canvas[d..d + 4].copy_from_slice(&f.buffer[s..s + 4]);
            }
        }
        raw.push(canvas.clone());
        delays += (f.delay as u32).max(2) * 10;
        match f.dispose {
            gif::DisposalMethod::Background => {
                for y in fy..(fy + fh).min(h) {
                    for x in fx..(fx + fw).min(w) {
                        let d = (y * w + x) * 4;
                        canvas[d..d + 4].fill(0);
                    }
                }
            }
            gif::DisposalMethod::Previous => {
                if let Some(b) = before {
                    canvas = b;
                }
            }
            _ => {}
        }
        if raw.len() >= MAX_FRAMES * 4 {
            break;
        }
    }
    if raw.is_empty() {
        return None;
    }
    let count = raw.len();
    let step = count.div_ceil(MAX_FRAMES).max(1);
    let frame_ms = (delays / count as u32 * step as u32).clamp(20, 1000);
    let scale = (MAX_SIDE as f32 / w.max(h) as f32).min(1.0);
    let (tw, th) = (((w as f32 * scale).round() as usize).max(1), ((h as f32 * scale).round() as usize).max(1));
    let frames = raw
        .iter()
        .step_by(step)
        .map(|src| {
            let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(tw as u32, th as u32);
            let out = buf.make_mut_bytes();
            for y in 0..th {
                let sy = (y * h / th).min(h - 1);
                for x in 0..tw {
                    let sx = (x * w / tw).min(w - 1);
                    let s = (sy * w + sx) * 4;
                    let d = (y * tw + x) * 4;
                    out[d..d + 4].copy_from_slice(&src[s..s + 4]);
                }
            }
            buf
        })
        .collect();
    Some(Decoded { frames, frame_ms })
}
