# to_ascii

把常见图片格式（PNG、JPEG、GIF、WebP、BMP 等）转换成 ASCII 字符画并写成文本文件。

## 构建

```sh
cargo build --release
```

## 使用

```sh
cargo run --release -- [OPTIONS] <INPUT>
```

输出默认写到当前目录（`.`），输出文件名与输入文件相同。

- 输入为单张图片时，可用 `-o/--output` 指定已存在的输出目录，或指定一个已存在的文件作为输出文件。
- 输入为目录时，递归遍历目录内的所有文件，成功解码的文件输出到输出目录，子目录层级会被忽略，无法解码的文件计入失败数。输出目录需要已经存在。
- 当输出路径与源图片路径相同时，输出会覆盖源文件。

输出宽度最大为 800 列，字符纵横比按 4 处理，以抵消等宽字符的高宽比。可用选项调整：

- `-o, --output <PATH>`：输出目录或已存在的输出文件，默认当前目录 `.`
- `-i, --invert`：反色输出
- `-m, --max-width <COLS>`：最大输出宽度，默认 800
- `--char-aspect-ratio <RATIO>`：字符纵横比，默认 4

## 开发环境

仓库包含 devenv 配置，进入 shell 后可获得 Rust nightly 工具链和 `git`：

```sh
devenv shell
```
