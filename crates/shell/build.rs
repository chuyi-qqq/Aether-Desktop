// Modified by Aether Desktop contributors on 2026-12-27, based on Smooth 0.6.0.
//! Embed the manifest and the Aether application mark, including on Windows GNU.
use std::{env, fs, path::PathBuf};
fn record(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for field in [0xffff, kind, 0xffff, id, 0, 0, if kind == 0 { 0 } else { 0x1030 }, 0, 0, 0, 0, 0] {
        out.extend(field.to_le_bytes());
    }
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}
fn logo(n: u32) -> Vec<u8> {
    let mut pixels = Vec::new();
    for y in 0..n {
        for x in 0..n {
            let mut rgba = [0u32; 4];
            for i in 0..16 {
                let px = ((x as f32 + (i % 4) as f32 * 0.25 + 0.125) / n as f32 - 0.5).abs();
                let py = (y as f32 + (i / 4) as f32 * 0.25 + 0.125) / n as f32;
                if (px - 0.265).max(0.).hypot(((py - 0.5).abs() - 0.265).max(0.)) > 0.235 {
                    continue;
                }
                let edge = (py - 0.15) * 0.52;
                let star = (px / 0.131).sqrt() + ((py - 0.714).abs() / 0.154).sqrt() < 1.;
                let mark = star || (py > 0.16 && py < 0.816 && px < edge + 0.036 && px > edge - 0.137);
                let t = py * 0.83 + px * 0.29;
                let color = if mark { [255, 255, 255] } else { [255, (204. - 154. * t) as u32, (99. - 20. * t) as u32] };
                for k in 0..3 {
                    rgba[k] += color[k]
                }
                rgba[3] += 255;
            }
            pixels.extend(rgba.map(|c| ((c + 8) / 16) as u8));
        }
    }
    pixels
}
fn main() {
    println!("cargo:rerun-if-changed=res");
    let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut res = Vec::new();
    record(&mut res, 0, 0, &[]);
    record(&mut res, 24, 1, include_bytes!("res/smooth.manifest"));
    let sizes = [16u32, 32, 48, 64, 128, 256];
    let mut group = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    for (i, n) in sizes.into_iter().enumerate() {
        let pixels = logo(n);
        if n == 128 {
            fs::write(dest.join("mark.bgra"), &pixels).unwrap();
        }
        let mut dib = Vec::new();
        for v in [40, n, 2 * n, 0x200001, 0, n * n * 4, 0, 0, 0, 0] {
            dib.extend(v.to_le_bytes());
        }
        for row in pixels.chunks_exact(n as usize * 4).rev() {
            dib.extend(row)
        }
        dib.resize(dib.len() + (n.div_ceil(32) * 4 * n) as usize, 0);
        record(&mut res, 3, i as u16 + 1, &dib);
        group.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        group.extend((dib.len() as u32).to_le_bytes());
        group.extend((i as u16 + 1).to_le_bytes());
    }
    record(&mut res, 14, 1, &group);
    let file = dest.join("aether.res");
    fs::write(&file, res).unwrap();
    println!("cargo:rustc-link-arg-bins={}", file.display());
}
