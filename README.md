# QR Code Generator (Rust)

A high-performance CLI-based QR code generator written in Rust. It takes a URL or text input, renders it as a beautiful ASCII/Unicode QR code directly in the terminal, and allows saving it as a PNG or SVG file.

## 🚀 Features

- **Terminal QR Rendering**: Outputs Unicode (Dense1x2) art QR codes directly in the terminal console for immediate inspection.
- **Multiple Format Support**: Automatically detects PNG and SVG extensions to save the QR code in the corresponding format.
- **Error Correction Level (ECC) Options**: Supports Low (`L`), Medium (`M`), Quartile (`Q`), and High (`H`).
- **Interactive Mode**: Prompts the user interactively for a URL/text input if run without any CLI arguments.
- **Custom Sizing**: Allows configuring the minimum image resolution (in pixels).

## 📦 Build & Install

### Prerequisites
- [Rust & Cargo](https://www.rust-lang.org/) (1.75 or higher recommended)

### Build the Project
```bash
git clone https://github.com/canejune/qrcode_gen.git
cd qrcode_gen
cargo build --release
```

The compiled binary will be generated under the `target/release/qrcode_gen` path.

## 🛠️ Usage

### Basic Usage (Generate QR code by passing a URL)
```bash
cargo run -- "https://github.com/canejune"
```

### Specifying Output File Name & Destination (`-o`, `--output`)
```bash
# Save as PNG
cargo run -- "https://github.com/canejune" -o my_qr.png

# Save as SVG
cargo run -- "https://github.com/canejune" -o my_qr.svg
```

### Customizing Image Size (`-s`, `--size`)
```bash
cargo run -- "https://github.com/canejune" -o qr_large.png -s 600
```

### Changing Error Correction Level (`-e`, `--ecc`)
```bash
cargo run -- "https://github.com/canejune" -e H
```

### Disabling Terminal Output (`-q`, `--quiet`)
```bash
cargo run -- "https://github.com/canejune" -q -o quiet_qr.png
```

### Interactive Mode (Run without arguments)
```bash
cargo run
# Enter URL or text to encode into QR code: https://github.com/canejune
```

## 🧪 Tests

To run the unit tests, use the following command:
```bash
cargo test
```

## 📄 License

MIT License
