# to_ascii

把常见图片格式（PNG、JPEG、GIF、WebP、BMP 等）转换成 ASCII 字符画并写到标准输出。

## 构建

```sh
cargo build --release
```

## 使用

```sh
cargo run --release -- <input.png|input.jpg>
```

输出宽度最大为 800 列，字符纵横比按 4 处理，以抵消等宽字符的高宽比。

## 开发环境

仓库包含 devenv 配置，进入 shell 后可获得 Rust nightly 工具链和 `git`：

```sh
devenv shell
```
