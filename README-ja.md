# tokei-slint

Raspberry Pi 用 Pimoroni HyperPixel 2r 円形ディスプレイ (480x480) 向けのアナログ時計アプリケーション。[Slint](https://slint.dev/) UI フレームワーク使用。

## 機能

- 2つの表示モード（タッチで切り替え）
  - **シンプルモード**: 時針のみ、大きな数字
  - **詳細モード**: 時針 + 分針 + 秒針、分マーカー付き
- Skia レンダラーによるスムーズなアニメーション
- 480x480 円形ディスプレイ向けデザイン

## 必要なハードウェア

- Raspberry Pi Zero 2 W（または新しい Pi モデル）
- Pimoroni HyperPixel 2r（480x480 円形タッチスクリーン）
- Raspberry Pi OS Lite Trixie (Debian 13, 64-bit) 以降
  - カーネル 6.12+ 必須（HyperPixel 2r パネルドライバを含む）

## インストール

### ビルド済みバイナリ

[Releases](https://github.com/task-jp/tokei-slint/releases) からダウンロード。

### ソースからビルド

```bash
# ネイティブビルド（Raspberry Pi 上）
cargo build --release --features pi

# クロスコンパイル（x86_64 ホストから）
SLINT_NO_QT=1 cargo build --release --target aarch64-unknown-linux-gnu --features pi
```

## Raspberry Pi の設定

### /boot/firmware/config.txt

```ini
dtoverlay=vc4-kms-v3d,nohdmi
dtoverlay=vc4-kms-dpi-hyperpixel2r
gpu_mem=128
```

### タイムゾーン

```bash
sudo timedatectl set-timezone Asia/Tokyo
```

## Systemd サービス

```bash
sudo cp tokei /usr/local/bin/
sudo cp tokei.service /etc/systemd/system/

sudo systemctl daemon-reload
sudo systemctl enable tokei
sudo systemctl start tokei
```

## クロスコンパイル

### 必要なツール

```bash
rustup target add aarch64-unknown-linux-gnu
sudo apt install gcc-aarch64-linux-gnu
```

### Sysroot の作成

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

## レンダラーの選択

| レンダラー | バイナリサイズ | メモリ | CPU | アニメーション |
|-----------|--------------|--------|-----|--------------|
| Skia（デフォルト） | 約 17 MB | 約 46 MB | 約 20% | スムーズ |
| FemtoVG | 約 12 MB | 約 84 MB | 約 3-5% | やや粗い |

Skia の代わりに FemtoVG を使用する場合：

```bash
cargo build --release --features pi-femtovg
```

## トラブルシューティング

### ディスプレイが表示されない

1. `config.txt` の設定を確認
2. ドライバの読み込みを確認：`dmesg | grep -i hyperpixel`
3. カーネルバージョンを確認：`uname -r`（6.12+ が必要）

### 時刻がずれる

```bash
timedatectl status
sudo timedatectl set-timezone <タイムゾーン>
```

## タッチサポート

タッチ入力には [hyperpixel2r-touch](https://github.com/task-jp/hyperpixel2r-touch) デーモンを使用してください。

## ライセンス

MIT License - [LICENSE](LICENSE) ファイルを参照。

## 関連プロジェクト

- [hyperpixel2r-touch](https://github.com/task-jp/hyperpixel2r-touch) - HyperPixel 2r 用タッチ入力デーモン
- [Slint](https://slint.dev/) - UI フレームワーク
- [Pimoroni HyperPixel 2r](https://shop.pimoroni.com/products/hyperpixel-2-1-round)
