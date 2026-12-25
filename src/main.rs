use std::cmp::min;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use clap::builder::OsStr;
use clap::{CommandFactory, Parser};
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
    #[arg(short, long, default_value_t = 800)]
    max_width: usize,
    #[arg(short, long, default_value = ".")]
    output: PathBuf,
    #[arg(short, long)]
    invert: bool,
}

impl Cli {
    fn validate(&self) -> Result<()> {
        if !self.input.exists() {
            return Err(format!("input path is not exists").into());
        }

        if self.input.is_dir() {
            if self.output.exists() && self.output.is_file() {
                return Err(format!("output is a file but the input is a dir").into());
            }
        }

        Ok(())
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if let Err(msg) = cli.validate() {
        Cli::command()
            .error(clap::error::ErrorKind::InvalidValue, msg)
            .exit();
    }

    let pairs = get_output_path(&cli.input, &cli.output)?;

    let ramp_map = build_ramp_map(cli.invert);

    let convert_cxt = ConvertCxt {
        char_aspect_ratio: cli.char_aspect_ratio,
        max_width: cli.max_width,
    };

    let res: Vec<Result<()>> = pairs
        .iter()
        .map(|e| once(&e.0, &e.1, &ramp_map, &convert_cxt))
        .collect();

    let (o,f)= res.into_iter().fold((0,0), |(o,f), r|{
        match r {
            Ok(_) => (o+1, f),
            Err(e) => {
                eprintln!("{:?}", e);
                (o, f+1)
            },
        }
    });

    eprintln!("succes: {}, failed: {}", o, f);

    Ok(())
}

fn get_output_path(input: &PathBuf, output: &PathBuf) -> Result<Vec<(PathBuf, PathBuf)>> {
    match (input.is_file(), output.is_file()) {
        (true, true) => Ok(vec![(input.to_path_buf(), output.to_path_buf())]),
        (true, false) => Ok(vec![(
            input.to_path_buf(),
            output
                .to_path_buf()
                .join(input.file_name().unwrap_or(&OsStr::from("out.txt"))),
        )]),
        (false, true) => Err(format!("output must be a dir").into()),
        (false, false) => Ok(WalkDir::new(input)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .map(|e| {
                (
                    e.path().to_path_buf(),
                    output.to_path_buf().join(e.file_name()),
                )
            })
            .collect()),
    }
}

fn once(
    input: &PathBuf,
    out: &PathBuf,
    ramp_map: &[u8; 256],
    convert_cxt: &ConvertCxt,
) -> Result<()> {
    let image = load_rgb_image(input)?;
    write_ascii(&image, &ramp_map, out, convert_cxt)?;
    Ok(())
}

fn load_rgb_image(path: &Path) -> Result<RgbImage> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    Ok(reader.decode()?.into_rgb8())
}

fn build_ramp_map(invert: bool) -> [u8; 256] {
    let max_index = ASCII_RAMP.len() - 1;
    std::array::from_fn(|luma| {
        let index = (max_index as f64 * luma as f64 / 255.0).round() as usize;
        if invert {
            ASCII_RAMP[69 - index]
        } else {
            ASCII_RAMP[index]
        }
    })
}

fn luma(pixel: &Rgb<u8>) -> u8 {
    let [r, g, b] = pixel.0.map(u32::from);
    ((r * 77 + g * 150 + b * 29) >> 8) as u8
}

fn write_ascii(
    image: &RgbImage,
    ramp_map: &[u8; 256],
    out: &Path,
    convert_cxt: &ConvertCxt,
) -> io::Result<()> {
    let src_w = image.width() as usize;
    let src_h = image.height() as usize;

    let dst_w = min(src_w, convert_cxt.max_width);
    let dst_h = (src_h * dst_w / (src_w * convert_cxt.char_aspect_ratio)).max(1);

    let src_columns: Vec<u32> = (0..dst_w).map(|x| (x * src_w / dst_w) as u32).collect();

    let file = File::create(out)?;
    let mut writer = BufWriter::new(file);

    let mut line = Vec::with_capacity(dst_w + 1);
    for y in 0..dst_h {
        let src_y = (y * src_h / dst_h) as u32;
        line.clear();
        for &src_x in &src_columns {
            let pixel = image.get_pixel(src_x, src_y);
            line.push(ramp_map[luma(pixel) as usize]);
        }
        line.push(b'\n');
        writer.write_all(&line)?;
    }
    writer.flush()
}
