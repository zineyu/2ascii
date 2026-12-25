use std::cmp::min;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::Parser;
use image::{ImageReader, Rgb, RgbImage};
use walkdir::WalkDir;
const IMAGE_EXTS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "bmp", "tif", "tiff", "ico", "avif",
];
const ASCII_RAMP: &[u8] =
    b" .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

struct ConvertCxt {
    char_aspect_ratio: usize,
    max_width: usize,
}

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    input: PathBuf,
    #[arg(long, default_value_t = 4)]
    char_aspect_ratio: usize,
    #[arg(long, default_value_t = 800)]
    max_width: usize,
    #[arg(short, long)]
    output: Option<PathBuf>,
    #[arg(short)]
    invert: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let ramp_map = build_ramp_map();

    let convert_cxt = ConvertCxt {
        char_aspect_ratio: cli.char_aspect_ratio,
        max_width: cli.max_width,
    };

    let mut stdout = io::stdout();

    let mut inputs: Vec<PathBuf> = Vec::new();

    if cli.input.is_dir() {
        inputs.extend(
            WalkDir::new(cli.input)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
                .filter(|e| {
                    e.path()
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| IMAGE_EXTS.contains(&ext))
                        .unwrap_or(false)
                })
                .map(|e| e.into_path()),
        )
    } else {
        inputs.push(cli.input);
    }

    let res: Vec<Result<()>> = inputs
        .iter()
        .map(|e| once(e, &ramp_map, &mut stdout, &convert_cxt))
        .collect();

    Ok(())
}

fn once<W: Write>(
    input: &PathBuf,
    ramp_map: &[u8; 256],
    out: &mut W,
    convert_cxt: &ConvertCxt,
) -> Result<()> {
    let image = load_rgb_image(&input)?;
    write_ascii(&image, &ramp_map, out, convert_cxt)?;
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

fn write_ascii<W: Write>(
    image: &RgbImage,
    ramp_map: &[u8; 256],
    out: &mut W,
    convert_cxt: &ConvertCxt,
) -> io::Result<()> {
    let src_w = image.width() as usize;
    let src_h = image.height() as usize;

    let dst_w = min(src_w, convert_cxt.max_width);
    let dst_h = (src_h * dst_w / (src_w * convert_cxt.char_aspect_ratio)).max(1);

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
