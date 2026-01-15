# tokei-slint

Analog clock application for Pimoroni HyperPixel 2r round display (480x480) on Raspberry Pi. Built with the [Slint](https://slint.dev/) UI framework.

"Tokei" (時計) means "clock" in Japanese.

## Features

- Two display modes (toggle by touch)
  - **Simple mode**: Hour hand only, large numerals
  - **Detailed mode**: Hour + minute + second hands, with minute markers
- Smooth animations with Skia renderer
- Designed for the round 480x480 display

## Hardware Requirements

- Raspberry Pi Zero 2 W (or newer Pi models)
- Pimoroni HyperPixel 2r (480x480 round touchscreen)
- Raspberry Pi OS Lite Trixie (Debian 13, 64-bit) or later
  - Kernel 6.12+ required (includes HyperPixel 2r panel driver)

## Installation

### Pre-built Binary

Download from [Releases](https://github.com/task-jp/tokei-slint/releases).

### From Source

```bash
# Native build (on Raspberry Pi)
cargo build --release --features pi

# Cross-compilation (from x86_64 host)
SLINT_NO_QT=1 cargo build --release --target aarch64-unknown-linux-gnu --features pi
```

## Raspberry Pi Configuration

### /boot/firmware/config.txt

```ini
dtoverlay=vc4-kms-v3d,nohdmi
dtoverlay=vc4-kms-dpi-hyperpixel2r
gpu_mem=128
```

### Timezone

```bash
sudo timedatectl set-timezone Asia/Tokyo
```

## Systemd Service

```bash
sudo cp tokei /usr/local/bin/
sudo cp tokei.service /etc/systemd/system/

sudo systemctl daemon-reload
sudo systemctl enable tokei
sudo systemctl start tokei
```

## Cross-Compilation

### Prerequisites

```bash
rustup target add aarch64-unknown-linux-gnu
sudo apt install gcc-aarch64-linux-gnu
```

### Creating a Sysroot

```bash
mkdir -p sysroot-pi/usr/lib/aarch64-linux-gnu
mkdir -p sysroot-pi/lib/aarch64-linux-gnu

rsync -avz pi@<host>:/usr/lib/aarch64-linux-gnu/ sysroot-pi/usr/lib/aarch64-linux-gnu/
rsync -avz pi@<host>:/lib/aarch64-linux-gnu/ sysroot-pi/lib/aarch64-linux-gnu/
rsync -avz pi@<host>:/usr/include/ sysroot-pi/usr/include/
```

### .cargo/config.toml

```toml
[target.aarch64-unknown-linux-gnu]
linker = "aarch64-linux-gnu-gcc"
rustflags = [
    "-C", "link-arg=--sysroot=/path/to/sysroot-pi",
    "-C", "link-arg=-B/path/to/sysroot-pi/usr/lib/aarch64-linux-gnu",
]

[env]
PKG_CONFIG_SYSROOT_DIR = "/path/to/sysroot-pi"
PKG_CONFIG_PATH = "/path/to/sysroot-pi/usr/lib/aarch64-linux-gnu/pkgconfig"
PKG_CONFIG_ALLOW_CROSS = "1"
```

## Renderer Options

| Renderer | Binary Size | Memory | CPU | Animation |
|----------|-------------|--------|-----|-----------|
| Skia (default) | ~17 MB | ~46 MB | ~20% | Smooth |
| FemtoVG | ~12 MB | ~84 MB | ~3-5% | Slightly rough |

To use FemtoVG instead of Skia:

```bash
cargo build --release --features pi-femtovg
```

## Troubleshooting

### Display not working

1. Check `config.txt` settings
2. Check driver loading: `dmesg | grep -i hyperpixel`
3. Check kernel version: `uname -r` (should be 6.12+)

### Clock time is wrong

```bash
timedatectl status
sudo timedatectl set-timezone <your-timezone>
```

## Touch Support

For touch input, use [hyperpixel2r-touch](https://github.com/task-jp/hyperpixel2r-touch) daemon.

## License

MIT License - see [LICENSE](LICENSE) file.

## Related Projects

- [hyperpixel2r-touch](https://github.com/task-jp/hyperpixel2r-touch) - Touch input daemon for HyperPixel 2r
- [Slint](https://slint.dev/) - UI framework
- [Pimoroni HyperPixel 2r](https://shop.pimoroni.com/products/hyperpixel-2-1-round)
