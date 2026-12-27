# m×coffee

Rust firmware for the M5Stack Core2 v1.1. Follow an espresso shot on a
320 × 240 display with pressure in bar, elapsed time, yield in grams and
flow in g/s. The piston and puck react to pressure, and the cup fills as the
scale reports weight.

![Simulated shot with pressure, yield and flow graphs beside the puck and cup](docs/shot-preview.png)

**Status** — The Rust dashboard and USB demo have been tested on a Core2.
Live pressure and scale readings still need verification on a connected
machine. The screenshot uses simulated data.

## Hardware

- M5Stack Core2 v1.1 - [AliExpress](https://aliexpress.com/item/1005006246734313.html)
- M5Stack Official VH3.96 - 4Pin Transfer Module Unit - [AliExpress](https://aliexpress.com/item/1005003297393440.html)
- WNK Pressure Sensor WNK80MA G-B-C3-3-P3 (gauge, 1% accuracy, 0-20bar, I2C, cable outlet, G1/8 male)- [AliExpress](https://aliexpress.com/item/1005003185769463.html)
- G1/8 FFM Fitting Tee - [AliExpress](https://aliexpress.com/item/1005005989816620.html?sku_id=12000035202091339)
- PTFE plumbing tape roll - see local store.
- A Bluetooth scale advertising as `LFSmart Scale` for yield and flow.

Connect the pressure sensor to the red Port A. USB alone is enough for demo
mode. In normal mode, dashes indicate a missing input.

## Install a prebuilt image

1. Download `mxcoffee-firmware.zip` from a [Rust release](https://github.com/focusshifter/mXcoffee/releases)
   or the **mxcoffee-firmware** artifact from a successful
   [rust-revival build](https://github.com/focusshifter/mXcoffee/actions?query=branch%3Arust-revival).
   Extract the archive. These instructions apply to the Rust package containing
   `FLASH.txt`, `firmware.bin` and `SHA256SUMS`. Older PlatformIO packages
   use a different layout.
2. Install [espflash 3.3.0](https://github.com/esp-rs/espflash/releases/tag/v3.3.0).
   Connect the Core2 by USB and close any serial monitor. Check
   `/dev/serial/by-id/` on Linux, `/dev/cu.*` on macOS or Device Manager
   on Windows to identify the serial port.
3. From the extracted directory, verify the checksum and write the image.
   Replace `/dev/ttyACM0` with your port, such as `COM3` on Windows.

**The merged image includes the bootloader and partition table. Writing it
at address `0x0` replaces saved settings.** Use these commands only for the
16 MB ESP32 Core2 v1.1 Rust image.

```sh
sha256sum -c SHA256SUMS
espflash write-bin --port /dev/ttyACM0 0x0 firmware.bin
```

On macOS use `shasum -a 256 -c SHA256SUMS`. In PowerShell compare
`Get-FileHash firmware.bin -Algorithm SHA256` with the value in `SHA256SUMS`.

## Build and flash from source

Install [Rust via rustup](https://rustup.rs/) and the
[ESP-IDF prerequisites](https://docs.espressif.com/projects/esp-idf/en/v5.3.2/esp32/get-started/).
The repository selects ESP-IDF 5.3.2. The commands below use a Linux shell.

```sh
rustup toolchain install stable
cargo +stable install espup ldproxy --locked
cargo +stable install espflash --version 3.3.0 --locked
espup install --targets esp32 --toolchain-version 1.86.0.0
source ~/export-esp.sh
```

Build from the repository root. For normal mode with live inputs, run

```sh
cargo +esp build --locked --release
espflash flash --port /dev/ttyACM0 target/xtensa-esp32-espidf/release/mxcoffee
```

For a repeating 40-second simulated shot, run

```sh
cargo +esp build --locked --release --features demo-loop
espflash flash --port /dev/ttyACM0 target/xtensa-esp32-espidf/release/mxcoffee
```

Rebuild and flash normal mode to restore live inputs. To inspect startup
messages, use `espflash monitor --port /dev/ttyACM0`. If the port is missing,
check the USB data cable and serial permissions. On Linux, users added to
the `dialout` group need to sign out and back in.

## Controls

| Core2 touch button | Action |
| --- | --- |
| A | Tap for diagnostics or hold for one second to dump a screenshot over serial |
| B | Toggle Bluetooth |
| C | Restart the device |

## Test and preview on Linux

The host tests and simulator use stable Rust. The simulator needs a graphical
desktop. Press **S** to cycle skins, **P** to toggle the panel preview and
**R** to restart the shot.

```sh
cargo +stable fmt --all -- --check
cargo +stable test --locked --target x86_64-unknown-linux-gnu --lib --examples
cargo +stable run --locked --target x86_64-unknown-linux-gnu --example ui_simulator
```

See [UI skins and video capture](docs/ui-skins.md) and [firmware rollback](docs/rollback.md).

## CI and releases

Pushes to `rust-revival` and `main`, pull requests, manual runs and `v*` tags
run [the firmware workflow](.github/workflows/rust_ci.yml). CI checks formatting,
runs host tests, lints the firmware with each skin separately and builds the
benchmark, demo and normal variants. Only the normal build is packaged.

Run `bash scripts/package-firmware.sh` with the ESP environment loaded to
create the same files locally under `target/firmware/`. Pushing a `v*` tag
on a verified Rust revision publishes a GitHub Release after both jobs pass.
Branch pushes produce test artifacts without publishing a release.
