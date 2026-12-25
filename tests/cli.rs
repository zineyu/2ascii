use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use image::{save_buffer_with_format, ExtendedColorType, ImageFormat, Rgb, RgbImage};

const BIN: &str = env!("CARGO_BIN_EXE_to_ascii");
const RAMP: &str = " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";

struct TestDir(PathBuf);

impl TestDir {
    fn new(label: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "to_ascii-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn out_dir(&self) -> PathBuf {
        let path = self.0.join("out");
        fs::create_dir_all(&path).unwrap();
        path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn solid_image(width: u32, height: u32, color: [u8; 3]) -> RgbImage {
    RgbImage::from_pixel(width, height, Rgb(color))
}

fn save_png(path: &Path, image: &RgbImage) {
    image.save_with_format(path, ImageFormat::Png).unwrap();
}

fn write_png(dir: &TestDir, name: &str, image: &RgbImage) -> PathBuf {
    let path = dir.join(name);
    save_png(&path, image);
    path
}

fn run(dir: &TestDir, input: &Path, args: &[&str]) -> Output {
    let output = Command::new(BIN)
        .current_dir(dir.out_dir())
        .args(args)
        .arg(input)
        .output()
        .expect("failed to run to_ascii");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"");
    output
}

fn output_path(dir: &TestDir, input: &Path) -> PathBuf {
    dir.out_dir().join(input.file_name().unwrap())
}

fn read_output(dir: &TestDir, input: &Path) -> String {
    let path = output_path(dir, input);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()))
}

fn convert(dir: &TestDir, input: &Path, args: &[&str]) -> String {
    run(dir, input, args);
    read_output(dir, input)
}

#[test]
fn white_pixel_prints_brightest_glyph() {
    let dir = TestDir::new("white");
    let input = write_png(&dir, "white.png", &solid_image(1, 1, [255, 255, 255]));

    assert_eq!(convert(&dir, &input, &[]), "$\n");
}

#[test]
fn black_pixel_prints_darkest_glyph() {
    let dir = TestDir::new("black");
    let input = write_png(&dir, "black.png", &solid_image(1, 1, [0, 0, 0]));

    assert_eq!(convert(&dir, &input, &[]), " \n");
}

#[test]
fn grayscale_values_map_to_expected_ramp_glyphs() {
    let dir = TestDir::new("gray");
    let mut image = RgbImage::new(4, 1);
    for (x, value) in [0u8, 85, 170, 255].into_iter().enumerate() {
        image.put_pixel(x as u32, 0, Rgb([value, value, value]));
    }
    let input = write_png(&dir, "gray.png", &image);

    assert_eq!(convert(&dir, &input, &[]), " {Q$\n");
}

#[test]
fn green_is_brighter_than_red_and_red_is_brighter_than_blue() {
    let dir = TestDir::new("channels");
    let mut image = RgbImage::new(3, 1);
    image.put_pixel(0, 0, Rgb([255, 0, 0]));
    image.put_pixel(1, 0, Rgb([0, 255, 0]));
    image.put_pixel(2, 0, Rgb([0, 0, 255]));
    let input = write_png(&dir, "channels.png", &image);

    let output = convert(&dir, &input, &[]);
    let glyphs: Vec<char> = output.trim_end_matches('\n').chars().collect();
    assert_eq!(glyphs.len(), 3);

    let ramp_index = |glyph: char| RAMP.find(glyph).expect("glyph must come from the ramp");
    assert!(ramp_index(glyphs[2]) < ramp_index(glyphs[0]));
    assert!(ramp_index(glyphs[0]) < ramp_index(glyphs[1]));
}

#[test]
fn default_output_uses_max_width_and_char_aspect_ratio() {
    let dir = TestDir::new("default-shape");
    let input = write_png(&dir, "square.png", &solid_image(8, 8, [255, 255, 255]));

    let output = convert(&dir, &input, &[]);
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines, vec!["$$$$$$$$"; 2]);
}

#[test]
fn max_width_limits_output_columns() {
    let dir = TestDir::new("max-width");
    let input = write_png(&dir, "square.png", &solid_image(80, 80, [255, 255, 255]));

    let output = convert(&dir, &input, &["--max-width", "40"]);
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 10);
    let expected = "$".repeat(40);
    assert!(lines.iter().all(|line| *line == expected));
}

#[test]
fn char_aspect_ratio_controls_output_rows() {
    let dir = TestDir::new("aspect");
    let input = write_png(&dir, "square.png", &solid_image(8, 8, [255, 255, 255]));

    let output = convert(&dir, &input, &["--char-aspect-ratio", "1"]);
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines, vec!["$$$$$$$$"; 8]);
}

#[test]
fn default_max_width_caps_wide_images_at_800_columns() {
    let dir = TestDir::new("cap");
    let input = write_png(&dir, "wide.png", &solid_image(900, 1, [255, 255, 255]));

    let output = convert(&dir, &input, &[]);
    assert_eq!(output, format!("{}\n", "$".repeat(800)));
}

#[test]
fn decodes_documented_image_formats() {
    let dir = TestDir::new("formats");
    let image = solid_image(1, 1, [255, 255, 255]);

    for format in [
        ImageFormat::Png,
        ImageFormat::Jpeg,
        ImageFormat::Gif,
        ImageFormat::WebP,
        ImageFormat::Bmp,
    ] {
        let path = dir.join(&format!("white.{}", format.extensions_str()[0]));
        save_buffer_with_format(
            &path,
            image.as_raw(),
            image.width(),
            image.height(),
            ExtendedColorType::Rgb8,
            format,
        )
        .unwrap();

        run(&dir, &path, &[]);
        assert_eq!(read_output(&dir, &path), "$\n", "format {format:?}");
    }
}

#[test]
fn output_flag_writes_to_existing_file() {
    let dir = TestDir::new("output-file");
    let input = write_png(&dir, "white.png", &solid_image(1, 1, [255, 255, 255]));
    let output_path = dir.join("requested.txt");
    fs::write(&output_path, "").unwrap();

    run(&dir, &input, &["-o", output_path.to_str().unwrap()]);

    assert_eq!(fs::read_to_string(&output_path).unwrap(), "$\n");
    assert_eq!(fs::read_dir(dir.out_dir()).unwrap().count(), 0);
}

#[test]
fn output_flag_writes_into_existing_directory() {
    let dir = TestDir::new("output-dir");
    let input = write_png(&dir, "white.png", &solid_image(1, 1, [255, 255, 255]));
    let output_dir = dir.join("custom");
    fs::create_dir_all(&output_dir).unwrap();

    run(&dir, &input, &["-o", output_dir.to_str().unwrap()]);

    assert_eq!(
        fs::read_to_string(output_dir.join("white.png")).unwrap(),
        "$\n"
    );
    assert_eq!(fs::read_dir(dir.out_dir()).unwrap().count(), 0);
}

#[test]
fn invert_flag_reverses_brightness_mapping() {
    let dir = TestDir::new("invert");
    let mut image = RgbImage::new(4, 1);
    for (x, value) in [0u8, 85, 170, 255].into_iter().enumerate() {
        image.put_pixel(x as u32, 0, Rgb([value, value, value]));
    }
    let input = write_png(&dir, "gray.png", &image);

    assert_eq!(convert(&dir, &input, &["-i"]), "$Q{ \n");
}

#[test]
fn directory_with_only_non_image_files_produces_no_output() {
    let dir = TestDir::new("dir-non-images");
    let root = dir.join("input");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("notes.txt"), "not an image").unwrap();
    fs::write(root.join("vector.svg"), "<svg/>").unwrap();

    let output = run(&dir, &root, &[]);

    assert_eq!(fs::read_dir(dir.out_dir()).unwrap().count(), 0);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("failed: 2"), "stderr: {stderr}");
}

#[test]
fn directory_converts_all_documented_image_formats() {
    let dir = TestDir::new("dir-formats");
    let root = dir.join("input");
    fs::create_dir_all(&root).unwrap();
    let image = solid_image(1, 1, [255, 255, 255]);
    let mut inputs = Vec::new();

    for format in [
        ImageFormat::Png,
        ImageFormat::Jpeg,
        ImageFormat::Gif,
        ImageFormat::WebP,
        ImageFormat::Bmp,
    ] {
        let path = root.join(format!("white.{}", format.extensions_str()[0]));
        save_buffer_with_format(
            &path,
            image.as_raw(),
            image.width(),
            image.height(),
            ExtendedColorType::Rgb8,
            format,
        )
        .unwrap();
        inputs.push(path);
    }
    fs::write(root.join("notes.txt"), "not an image").unwrap();

    let output = run(&dir, &root, &[]);
    for path in &inputs {
        assert_eq!(read_output(&dir, path), "$\n", "input {}", path.display());
    }
    assert!(!output_path(&dir, &root.join("notes.txt")).exists());
    assert_eq!(fs::read_dir(dir.out_dir()).unwrap().count(), inputs.len());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("failed: 1"), "stderr: {stderr}");
}

#[test]
fn corrupt_image_in_directory_does_not_stop_other_files() {
    let dir = TestDir::new("dir-corrupt");
    let root = dir.join("input");
    fs::create_dir_all(&root).unwrap();
    save_png(&root.join("valid.png"), &solid_image(1, 1, [255, 255, 255]));
    fs::write(root.join("broken.png"), "not a png").unwrap();

    let output = run(&dir, &root, &[]);
    assert_eq!(read_output(&dir, &root.join("valid.png")), "$\n");
    assert!(!output_path(&dir, &root.join("broken.png")).exists());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("failed: 1"), "stderr: {stderr}");
}

#[test]
fn directory_input_flattens_nested_outputs_into_output_directory() {
    let dir = TestDir::new("directory");
    let root = dir.join("input");
    fs::create_dir_all(root.join("nested")).unwrap();
    save_png(&root.join("black.png"), &solid_image(1, 1, [0, 0, 0]));
    save_png(
        &root.join("nested/white.png"),
        &solid_image(1, 1, [255, 255, 255]),
    );
    fs::write(root.join("notes.txt"), "not an image").unwrap();

    let output = run(&dir, &root, &[]);
    assert_eq!(read_output(&dir, &root.join("black.png")), " \n");
    assert_eq!(read_output(&dir, &root.join("nested/white.png")), "$\n");
    assert!(!dir.out_dir().join("nested").exists());
    assert!(!output_path(&dir, &root.join("notes.txt")).exists());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("failed: 1"), "stderr: {stderr}");
}
