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
/// All frames of one GIF together stay below this, in bytes.
const MAX_BYTES: usize = 100 * 1024 * 1024;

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

/// Turns GIF bytes into full frames, scaled down and thinned out if needed.
pub fn decode(bytes: &[u8]) -> Option<Decoded> {
    decode_to(bytes, MAX_SIDE, MAX_FRAMES)
}

/// The same with room for bigger pictures and more frames, for banners.
/// A long GIF keeps its whole length: frames are left out evenly, never cut off at the end.
pub fn decode_to(bytes: &[u8], side: u32, most: usize) -> Option<Decoded> {
    let mut opts = gif::DecodeOptions::new();
    opts.skip_frame_decoding(true);
    let mut dec = opts.read_info(bytes).ok()?;
    let mut count = 0usize;
    while count < 2000 && dec.next_frame_info().ok().flatten().is_some() {
        count += 1;
    }

    let mut opts = gif::DecodeOptions::new();
    opts.set_color_output(gif::ColorOutput::RGBA);
    let mut dec = opts.read_info(bytes).ok()?;
    let (w, h) = (dec.width() as usize, dec.height() as usize);
    if w == 0 || h == 0 {
        return None;
    }
    let scale = (side as f32 / w.max(h) as f32).min(1.0);
    let (tw, th) = (((w as f32 * scale).round() as usize).max(1), ((h as f32 * scale).round() as usize).max(1));
    let most = most.min(MAX_BYTES / (tw * th * 4)).clamp(1, count.max(1));
    let mut canvas = vec![0u8; w * h * 4];
    let mut frames = Vec::new();
    let (mut delays, mut seen) = (0u32, 0usize);
    while seen < count {
        let Some(f) = dec.read_next_frame().ok().flatten() else { break };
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
        if seen == 0 || seen * most / count != (seen - 1) * most / count {
            frames.push(shrink(&canvas, (w, h), (tw, th)));
        }
        seen += 1;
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
    }
    if frames.is_empty() {
        return None;
    }
    // spread over the frames that are left, so it plays as fast as the original
    let frame_ms = (delays / frames.len() as u32).clamp(20, 1000);
    Some(Decoded { frames, frame_ms })
}

/// One frame at the wanted size; each new pixel is the mean of the ones it covers.
fn shrink(src: &[u8], (w, h): (usize, usize), (tw, th): (usize, usize)) -> SharedPixelBuffer<Rgba8Pixel> {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(tw as u32, th as u32);
    let out = buf.make_mut_bytes();
    if (w, h) == (tw, th) {
        out.copy_from_slice(src);
        return buf;
    }
    for y in 0..th {
        let ys = y * h / th..((y + 1) * h / th).max(y * h / th + 1);
        for x in 0..tw {
            let xs = x * w / tw..((x + 1) * w / tw).max(x * w / tw + 1);
            // clear pixels carry no colour, or edges would turn dark
            let (mut c, mut a, mut n) = ([0u32; 3], 0u32, 0u32);
            for sy in ys.clone() {
                for s in src[(sy * w + xs.start) * 4..(sy * w + xs.end) * 4].chunks_exact(4) {
                    if s[3] > 0 {
                        c.iter_mut().zip(s).for_each(|(v, p)| *v += *p as u32);
                        a += 1;
                    }
                    n += 1;
                }
            }
            let d = (y * tw + x) * 4;
            if a > 0 {
                out[d..d + 4].copy_from_slice(&[(c[0] / a) as u8, (c[1] / a) as u8, (c[2] / a) as u8, (a * 255 / n) as u8]);
            }
        }
    }
    buf
}

#[cfg(test)]
mod tests {
    /// `n` full frames of 8x4, 30 ms each, every one a little redder.
    fn gif_of(n: u8) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = gif::Encoder::new(&mut out, 8, 4, &[]).unwrap();
        for i in 0..n {
            let mut px: Vec<u8> = [i, 0, 0, 255].repeat(32);
            let mut f = gif::Frame::from_rgba(8, 4, &mut px);
            f.delay = 3;
            enc.write_frame(&f).unwrap();
        }
        drop(enc);
        out
    }

    #[test]
    fn long_gifs_keep_their_length_and_their_end() {
        let d = super::decode_to(&gif_of(250), 4, 90).unwrap();
        assert_eq!((d.frames.len(), d.frames[0].width(), d.frames[0].height()), (90, 4, 2));
        assert!(d.frames.last().unwrap().as_bytes()[0] > 240, "the end is still there");
        let long = d.frame_ms * d.frames.len() as u32;
        assert!((7200..=7600).contains(&long), "{long}");
        assert_eq!(super::decode(&gif_of(5)).unwrap().frames.len(), 5);
    }
}
