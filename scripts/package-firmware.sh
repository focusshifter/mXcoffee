#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
# Build last so a previous benchmark or demo can never be the release image.
cargo +esp build --locked --release --target xtensa-esp32-espidf --target-dir target --bin mxcoffee
elf=target/xtensa-esp32-espidf/release/mxcoffee
out=target/firmware
mkdir -p "$out"
# Use espflash's bootloader and partition layout, as with espflash flash.
# ESP-IDF's generated example table only reserves 1 MiB for the application.
espflash save-image --chip esp32 --flash-size 16mb --merge --skip-padding \
  "$elf" "$out/firmware.bin"

cd "$out"
python3 - <<'PY'
import struct
from pathlib import Path

image = Path("firmware.bin").read_bytes()
if image[0x1000:0x1001] != b"\xe9" or image[0x10000:0x10001] != b"\xe9":
    raise SystemExit("Missing ESP32 bootloader or application")
factory = None
for pos in range(0x8000, 0x9000, 32):
    magic, kind, subtype, offset, size = struct.unpack_from("<HBBII", image, pos)
    if magic != 0x50AA:
        break
    if kind == subtype == 0:
        factory = (offset, size)
        break
if factory is None:
    raise SystemExit("Missing factory partition")
offset, size = factory
if offset != 0x10000 or not offset < len(image) <= offset + size <= 16 * 1024**2:
    raise SystemExit("Application does not fit the Core2 factory partition")
PY

cat >FLASH.txt <<'EOF'
mXcoffee for M5Stack Core2 v1.1 (ESP32, 16 MB), normal mode

firmware.bin is a merged image including the bootloader and partition table.
Writing it replaces saved settings. Use a USB data cable and close serial monitors.
With espflash 3.3.0 installed, replace PORT with your serial port and run

    espflash write-bin --port PORT 0x0 firmware.bin

Use address 0x0 only for this merged image. Do not flash it at 0x10000.
EOF
sha256sum firmware.bin > SHA256SUMS
sha256sum -c SHA256SUMS
