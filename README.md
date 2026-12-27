# WheelFFB Enhanced — by ProlificOracle

Public beta (R8). A community fork of gorys4121's WheelFFB for GTA VI, inspired by the driving feel of ikt's GTA V Manual Transmission. Aimed at flatscreen and VR players alike; VR is not required.

## Enhanced by ProlificOracle

- Individual tire slip, load, grip and weight-transfer steering response.
- Suspension-driven road surface detail and directional curb feedback.
- More noticeable impacts, with bounded collision feedback and anti-spike validation.
- G920-specific pedal and force-feedback tuning.
- Exclude PlayStation/Xbox gamepads from the wheel device list; preserve native stick gestures.
- Automatic DualSense/native gamepad control for motorcycles and bicycles.
- Retain safety filtering, soft clipping, and native steering behavior when controller input takes priority.

## Compatibility / testing

Windows x64, DirectInput, the existing WheelFFB-compatible LARP/VODKA runner and game build 1.0.2.1. Tested by ProlificOracle on Logitech G920 + DualSense using LARP VR 0.9.37. Other hardware and flatscreen/VODKA combinations are not independently verified. Controller switching and minigame changes have automated tests; broader in-game validation is pending. No game files or runner included.

31 offline tests passed on the R8 build. Not an official Rockstar product; single-player use only. Start at reduced force, particularly on high-torque direct-drive wheels. Use the F8 settings menu and calibrate your own pedals; keep safety filtering enabled.

## Download

[WheelFFB-Enhanced-0.1.0-beta.1.zip](https://github.com/ProlificOracle/WheelFFB-Enhanced/releases/download/v0.1.0-beta.1/WheelFFB-Enhanced-0.1.0-beta.1.zip) (binary and corresponding source).

SHA-256: e600f942f5192986e67e7299f0aea825d50d4b493cd38709931c3d0e0ea68cb7

## Install

1. Close the game and launcher. Back up any original WheelFFB.asi and WheelFFB.ini.
2. Extract the release into your existing runner's mods directory. Keep only one WheelFFB plugin active.
3. Open the game's F8 wheel settings, bind/calibrate your hardware, and adjust safe force gain.
4. To remove, close the game, remove the Enhanced plugin and restore your backup.

The included INI is a generic starting point, not ProlificOracle's personal calibration. G920 tested force settings: 0.95 overall gain, 1.15 road gain, 0.08 minimum force; begin below these and tune. Do not copy another person's brake calibration.

## Build

Windows x64 with Rust stable (edition 2024) and MSVC installed. Run cargo build --release --locked. Rename target/release/WheelFFB.dll to WheelFFB.asi. Run the standalone tests described in TESTING.md. The release binary is built from this source. Original upstream documentation is preserved in UPSTREAM-README.md; its version and update instructions are historical, not Enhanced release instructions.

## Credits

- **ProlificOracle** — creator and maintainer of the Enhanced Edition; directed, developed and playtested the FFB overhaul, suspension and road surface feedback, directional curb effects, collision response, G920 tuning and controller coexistence.
- **[gorys4121](https://github.com/gorys4121/Larp-FFB-mod)** — original WheelFFB and its foundational implementation.
- **[kingdroids66](https://github.com/kingdroids66)** — upstream map/pause isolation, live toggle, camera presets and input stability contributions.
- **[kipavy](https://github.com/kipavy/gta6-wheel)** — wheel/vehicle telemetry research, steering, gearbox and vehicle integration and FFB safety concepts.
- **[maruyamajin](https://github.com/maruyamajin/wheel-bridge)** — hardware integration and FFB safety concepts (original credits include Monocoque and Boxflat).
- **[jackonick](https://github.com/jackonick/Manual-6)** — gearbox hook and transmission research.
- **[ikt](https://github.com/ikt32/GTAVManualTransmission)** — GTA V Manual Transmission, primary design and driving-feel inspiration. The Enhanced physics implementation uses GTA VI telemetry; this is not an official port or endorsement.

See the original README and source headers for their full attribution. The fork is GPL-3.0, consistent with the original WheelFFB manifest; original notices are retained. See LICENSE.