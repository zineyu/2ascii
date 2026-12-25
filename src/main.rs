use std::cmp::min;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::Parser;
use image::{ImageReader, Rgb, RgbImage};

const ASCII_RAMP: &[u8] =
    b" .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";

const CHAR_ASPECT_RATIO: usize = 4;

const MAX_WIDTH: usize = 800;

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    input: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let image = load_rgb_image(&cli.input)?;
    let ramp_map = build_ramp_map();

    let stdout = io::stdout();
    let mut out = stdout.lock();
    write_ascii(&image, &ramp_map, &mut out)?;

    Ok(())
}

fn load_rgb_image(path: &Path) -> Result<RgbImage> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    Ok(reader.decode()?.into_rgb8())
}

fn build_ramp_map() -> [u8; 256] {
    let max_index = ASCII_RAMP.len() - 1;
    std::array::from_fn(|luma| {
        let index = (max_index as f64 * luma as f64 / 255.0).round() as usize;
        ASCII_RAMP[index]
    })
}

fn luma(pixel: &Rgb<u8>) -> u8 {
    let [r, g, b] = pixel.0.map(u32::from);
    ((r * 77 + g * 150 + b * 29) >> 8) as u8
}

fn write_ascii<W: Write>(image: &RgbImage, ramp_map: &[u8; 256], out: &mut W) -> io::Result<()> {
    let src_w = image.width() as usize;
    let src_h = image.height() as usize;

    let dst_w = min(src_w, MAX_WIDTH);
    let dst_h = (src_h * dst_w / (src_w * CHAR_ASPECT_RATIO)).max(1);

    let src_columns: Vec<u32> = (0..dst_w).map(|x| (x * src_w / dst_w) as u32).collect();

    let mut line = Vec::with_capacity(dst_w + 1);
    for y in 0..dst_h {
        let src_y = (y * src_h / dst_h) as u32;
        line.clear();
        for &src_x in &src_columns {
            let pixel = image.get_pixel(src_x, src_y);
            line.push(ramp_map[luma(pixel) as usize]);
        }
        line.push(b'\n');
        out.write_all(&line)?;
    }

    Ok(())
}
