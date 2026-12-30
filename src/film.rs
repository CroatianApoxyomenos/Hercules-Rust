//! Films: AVI files with Motion JPEG pictures of any size and plain (PCM) sound, as tools/films.js and video editors write them
use crate::data::{Res, Wave};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Films of a folder: NUMBER.avi or NUMBER-any-name.avi
pub fn shelf(folder: &Path) -> Vec<(i32, PathBuf)> {
    let mut l: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| { let p = e.path(); if !p.extension()?.eq_ignore_ascii_case("avi") { return None; } let name = p.file_stem()?.to_str()?; let n = &name[..name.find(|c: char| !c.is_ascii_digit()).unwrap_or(name.len())]; Some((n.parse().ok()?, p)) }).collect(); l.sort(); l
}
/// shortcut: the whole file is held in memory; read it bit by bit if films get longer than a few minutes
pub struct Film { data: Vec<u8>, frames: Vec<(usize, usize)>, /** milliseconds */ pub frame: f64, pub wave: Option<Arc<Wave>> }
impl Film {
    pub fn open(path: &Path) -> Res<Film> { std::fs::read(path).map_err(|e| e.to_string()).and_then(Film::new).map_err(|e| format!("{}: {e}", path.file_name().unwrap_or_default().to_string_lossy())) }
    pub fn new(data: Vec<u8>) -> Res<Film> {
        if data.len() < 12 || &data[..4] != b"RIFF" || &data[8..11] != b"AVI" { return Err("not an AVI file".into()); }
        let u32 = |o: usize| data.get(o..o + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])); let u16 = |o: usize| (u32(o) & 0xffff) as usize;
        let (mut q, mut stream, mut kind, mut video, mut audio) = (0, 0, [0u8; 4], None, None); let (mut frame, mut frames, mut pcm) = (0.0, vec![], vec![]);
        while q + 8 <= data.len() {
            let (id, n, at) = (&data[q..q + 4], u32(q + 4) as usize, q + 8); if id == b"RIFF" || id == b"LIST" { q = if data.get(at..at + 4) == Some(b"INFO") { at + n + (n & 1) } else { at + 4 }; continue; } let end = at.saturating_add(n).min(data.len()); // lists are walked through, so long files of several parts work as well
            match id {
                b"strh" => { stream += 1; kind.copy_from_slice(data.get(at..at + 4).unwrap_or(&[0; 4])); if &kind == b"vids" && video.is_none() { let (scale, rate) = (u32(at + 20), u32(at + 24)); if scale == 0 || rate == 0 { return Err("no frame rate".into()); } frame = scale as f64 * 1000.0 / rate as f64; } }
                b"strf" if &kind == b"vids" && video.is_none() => { let c = data.get(at + 16..at + 20).unwrap_or(&[]); if !c.eq_ignore_ascii_case(b"MJPG") { return Err(format!("the pictures are {}, but must be Motion JPEG (MJPG)", String::from_utf8_lossy(c))); } video = Some(stream - 1); }
                b"strf" if &kind == b"auds" && audio.is_none() => { let (tag, ch, rate, bits) = (u16(at), u16(at + 2), u32(at + 4), u16(at + 14)); if !(tag == 1 || tag == 0xfffe) || !(bits == 8 || bits == 16) || ch == 0 || rate == 0 { return Err("the sound must be PCM with 8 or 16 bits".into()); } audio = Some((stream - 1, ch, rate, bits)); }
                _ if id[0].is_ascii_digit() && id[1].is_ascii_digit() => { let s = (id[0] - b'0') as i32 * 10 + (id[1] - b'0') as i32; if Some(s) == video && (&id[2..] == b"dc" || &id[2..] == b"db") { frames.push((at, end)); } else if let (Some((a, ch, _, bits)), b"wb") = (audio, &id[2..]) { if a == s { let one = |b: &[u8]| if bits == 8 { (b[0] as i32 - 128) << 8 } else { i16::from_le_bytes([b[0], b[1]]) as i32 }; pcm.extend(data[at..end].chunks_exact(ch * bits / 8).map(|c| (c.chunks_exact(bits / 8).map(one).sum::<i32>() / ch as i32) as i16)); } } }
                _ => {}
            }
            q = end + (n & 1);
        }
        if frames.is_empty() { return Err("no pictures".into()); } let wave = audio.filter(|_| !pcm.is_empty()).map(|a| Arc::new(Wave { rate: a.2 as i32, looped: false, pcm })); Ok(Film { data, frames, frame, wave })
    }
    pub fn len(&self) -> usize { self.frames.len() }
    pub fn is_empty(&self) -> bool { self.frames.is_empty() }
    /// Picture n, stretched to w x h as 0xRRGGBB; None: the one before stays
    pub fn picture(&self, n: usize, w: usize, h: usize) -> Option<Vec<u32>> {
        let &(a, z) = self.frames.get(n)?; let mut d = jpeg_decoder::Decoder::new(&self.data[a..z]); let p = d.decode().ok()?; let i = d.info()?; let (iw, ih) = (i.width as usize, i.height as usize);
        let one = match i.pixel_format { jpeg_decoder::PixelFormat::RGB24 => 3, jpeg_decoder::PixelFormat::L8 => 1, _ => return None };
        if w > iw && h > ih { // larger than the film: every dot is mixed from the four around its place
            let place = |k: usize, n: usize, of: usize| { let q = ((k * 2 + 1) * of * 128 / n).saturating_sub(128); (q >> 8, (q >> 8).min(of - 2) + 1, q & 255) }; let cols: Vec<_> = (0..w).map(|x| place(x, w, iw)).collect(); let mut o = Vec::with_capacity(w * h); if iw < 2 || ih < 2 { return None; }
            for y in 0..h { let (a, b, f) = place(y, h, ih); let (a, b) = (&p[a * iw * one..(a + 1) * iw * one], &p[b * iw * one..(b + 1) * iw * one]); for &(l, r, g) in &cols { let c = |j: usize| { let j = j.min(one - 1); let m = |s: &[u8]| s[l * one + j] as usize * (256 - g) + s[r * one + j] as usize * g; ((m(a) * (256 - f) + m(b) * f) >> 16) as u32 }; o.push(c(0) << 16 | c(1) << 8 | c(2)); } } return Some(o);
        }
        Some((0..w * h).map(|k| { let at = (k / w * ih / h * iw + k % w * iw / w) * one; let c = |j: usize| p[at + j.min(one - 1)] as u32; c(0) << 16 | c(1) << 8 | c(2) }).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chunk(id: &[u8], d: &[u8]) -> Vec<u8> { let mut b = id.to_vec(); b.extend((d.len() as u32).to_le_bytes()); b.extend(d); if d.len() & 1 == 1 { b.push(0); } b }
    fn small(codec: &[u8]) -> Vec<u8> {
        let words = |l: &[u32]| l.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>(); let head = |k: &[u8]| chunk(b"strh", &[k, &words(&[0, 0, 0, 0, 1, 10])].concat());
        let l = [b"AVI ".to_vec(), chunk(b"LIST", &[b"strl".to_vec(), head(b"vids"), chunk(b"strf", &[&words(&[40, 8, 8, 0]), codec].concat())].concat()), chunk(b"LIST", &[b"strl".to_vec(), head(b"auds"), chunk(b"strf", &[1, 0, 2, 0, 100, 0, 0, 0, 0, 0, 0, 0, 4, 0, 16, 0])].concat()), chunk(b"LIST", &[b"movi".to_vec(), chunk(b"00dc", &[1, 2, 3]), chunk(b"01wb", &[10, 0, 20, 0, 0, 1, 0, 3]), chunk(b"00dc", &[])].concat())].concat(); chunk(b"RIFF", &l)
    }
    #[test] fn reads_streams() { let f = Film::new(small(b"MJPG")).unwrap(); assert_eq!((f.len(), f.frame), (2, 100.0)); let w = f.wave.clone().unwrap(); assert_eq!((w.rate, &w.pcm[..]), (100, &[15i16, 512][..])); assert!(f.picture(0, 4, 4).is_none() && f.picture(1, 4, 4).is_none() && f.picture(2, 4, 4).is_none()); }
    #[test] fn refuses_others() { assert!(Film::new(small(b"H264")).err().unwrap().contains("H264")); assert!(Film::new(b"RIFF".to_vec()).is_err()); let mut b = small(b"MJPG"); while b.pop().is_some() { let _ = Film::new(b.clone()); } } // a cut-off file is no crash
}
