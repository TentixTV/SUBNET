//! Plays the welcome film with the video decoder that Windows brings along. A thread decodes a few
//! frames ahead; the window asks for the picture that belongs to its own clock.

use std::cell::RefCell;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TryRecvError};
use std::time::Instant;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use windows::core::{w, Error, Interface, Result};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::UI::Shell::SHCreateMemStream;

static FILM: &[u8] = include_bytes!("../../../assets/film/intro-de.mp4");
static FILM_EN: &[u8] = include_bytes!("../../../assets/film/intro-en.mp4");

/// A picture and the second it belongs to.
type Frame = (f32, SharedPixelBuffer<Rgba8Pixel>);

struct Playing {
    frames: Receiver<Frame>,
    next: Option<Frame>,
    now: Image,
}

thread_local! {
    static OPENING: RefCell<Option<Opening>> = const { RefCell::new(None) };
    static PLAYING: RefCell<Option<Playing>> = const { RefCell::new(None) };
}

/// Opens the film from its first frame; ask again until the answer is not 0.
/// 0: still opening, 1: it plays, 2: this Windows cannot play it.
pub fn start() -> i32 {
    OPENING.with_borrow_mut(|o| {
        let (since, opened, _) = o.get_or_insert_with(open_beside);
        let ok = match opened.try_recv() {
            Err(TryRecvError::Empty) if since.elapsed().as_secs() < 20 => return 0,
            answer => answer.unwrap_or(false),
        };
        let frames = o.take().map(|(_, _, frames)| frames);
        PLAYING.set(frames.filter(|_| ok).map(|frames| Playing { frames, next: None, now: Image::default() }));
        if ok { 1 } else { 2 }
    })
}

type Opening = (Instant, Receiver<bool>, Receiver<Frame>);

fn open_beside() -> Opening {
    let (ready, opened) = sync_channel(1);
    let (send, frames) = sync_channel(6);
    std::thread::spawn(move || {
        let film = open(if crate::lang::german() { FILM } else { FILM_EN });
        let _ = ready.send(film.is_ok());
        if let Ok(film) = film {
            let _ = decode(&film, &send);
        }
    });
    (Instant::now(), opened, frames)
}

/// Ends the film; the thread stops at its next frame.
pub fn stop() {
    OPENING.set(None);
    PLAYING.set(None);
}

/// The picture for second `t`.
pub fn frame(t: f32) -> Image {
    PLAYING.with_borrow_mut(|p| {
        let Some(p) = p else { return Image::default() };
        let mut hit = None;
        loop {
            if p.next.is_none() {
                p.next = p.frames.try_recv().ok();
            }
            match p.next.take() {
                Some(f) if f.0 <= t => hit = Some(f.1),
                later => {
                    p.next = later;
                    break;
                }
            }
        }
        if let Some(buf) = hit {
            p.now = Image::from_rgba8(buf);
        }
        p.now.clone()
    })
}

const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

struct Film {
    reader: IMFSourceReader,
    width: usize,
    height: usize,
    /// the rows come from the bottom up
    flipped: bool,
}

fn open(bytes: &[u8]) -> Result<Film> {
    // SAFETY: plain COM calls; every pointer handed over outlives its call
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        MFStartup(MF_VERSION, MFSTARTUP_LITE)?;
        let stream = SHCreateMemStream(Some(bytes)).ok_or_else(Error::from_thread)?;
        let stream = MFCreateMFByteStreamOnStream(&stream)?;
        stream.cast::<IMFAttributes>()?.SetString(&MF_BYTESTREAM_CONTENT_TYPE, w!("video/mp4"))?;
        let mut wish = None;
        MFCreateAttributes(&mut wish, 1)?;
        let wish = wish.ok_or_else(Error::from_thread)?;
        wish.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
        let reader = MFCreateSourceReaderFromByteStream(&stream, &wish)?;
        reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
        reader.SetStreamSelection(VIDEO, true)?;
        let kind = MFCreateMediaType()?;
        kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        kind.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        reader.SetCurrentMediaType(VIDEO, None, &kind)?;
        let got = reader.GetCurrentMediaType(VIDEO)?;
        let size = got.GetUINT64(&MF_MT_FRAME_SIZE)?;
        let flipped = got.GetUINT32(&MF_MT_DEFAULT_STRIDE).is_ok_and(|s| (s as i32) < 0);
        Ok(Film { reader, width: (size >> 32) as usize, height: size as u32 as usize, flipped })
    }
}

/// Sends every frame until the film ends or nobody watches anymore.
fn decode(film: &Film, out: &SyncSender<Frame>) -> Result<()> {
    let row = film.width * 4;
    loop {
        let (mut flags, mut time, mut sample) = (0u32, 0i64, None);
        // SAFETY: the out pointers live on this stack; the buffer is read only between Lock and Unlock
        unsafe {
            film.reader.ReadSample(VIDEO, 0, None, Some(&mut flags), Some(&mut time), Some(&mut sample))?;
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                return Ok(());
            }
            let Some(sample) = sample else { continue };
            let data = sample.ConvertToContiguousBuffer()?;
            let (mut from, mut len) = (std::ptr::null_mut(), 0u32);
            data.Lock(&mut from, None, Some(&mut len))?;
            let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(film.width as u32, film.height as u32);
            if len as usize >= row * film.height {
                let bytes = std::slice::from_raw_parts(from, row * film.height);
                for (y, line) in buf.make_mut_slice().chunks_exact_mut(film.width).enumerate() {
                    let y = if film.flipped { film.height - 1 - y } else { y };
                    for (o, p) in line.iter_mut().zip(bytes[y * row..][..row].chunks_exact(4)) {
                        *o = Rgba8Pixel::new(p[2], p[1], p[0], 255);
                    }
                }
            }
            data.Unlock()?;
            if out.send((time as f32 / 1e7, buf)).is_err() {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_plays_the_film() {
        let film = std::thread::spawn(|| {
            let film = open(FILM).unwrap();
            let (send, frames) = sync_channel(400);
            let watch = std::thread::spawn(move || frames.iter().take(300).collect::<Vec<Frame>>());
            decode(&film, &send).unwrap();
            watch.join().unwrap()
        });
        let frames = film.join().unwrap();
        assert_eq!(frames.len(), 300);
        assert!(frames.windows(2).all(|w| (0.01..0.03).contains(&(w[1].0 - w[0].0))), "60 frames per second");
        let last = &frames[299].1;
        assert_eq!((last.width(), last.height()), (1920, 1080));
        assert!(last.as_slice().iter().filter(|p| p.b > 60).count() > 10_000, "there is a picture");
    }
}
