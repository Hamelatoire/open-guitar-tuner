# Open Guitar Tuner

A guitar and bass tuner, written in Rust. It comes in two forms that share the same pitch
detection:

- **VST3 and CLAP plugins** for any DAW, built with [nih-plug](https://github.com/robbert-vdh/nih-plug) and egui.
- **A Max for Live device** for Ableton Live, drawn right in Live's device view.

What it does:

- Tunes anything from a 5-string bass's low B (31 Hz) up to the top of a guitar neck.
- Chromatic mode, or a preset tuning that shows which string you're on: standard, half step
  down, drop D, DADGAD, open G and 7-string guitar, and 4-string, 5-string and drop D bass.
- A needle from 50 cents flat to 50 cents sharp, plus a strobe that stands still when the
  string is in tune.
- Adjustable reference pitch (A4 from 415 to 466 Hz).
- Passes audio through with no added latency, or mutes the output while you tune.

## Installing

Download the zips for your system from the
[latest release](https://github.com/Hamelatoire/open-guitar-tuner/releases/latest).

**Plugins** (`open-guitar-tuner-plugins-*.zip`): copy `Open Guitar Tuner.vst3` and
`Open Guitar Tuner.clap` into your plugin folders.

| System  | VST3                                   | CLAP                                   |
| ------- | -------------------------------------- | -------------------------------------- |
| Windows | `C:\Program Files\Common Files\VST3`   | `C:\Program Files\Common Files\CLAP`   |
| macOS   | `~/Library/Audio/Plug-Ins/VST3`        | `~/Library/Audio/Plug-Ins/CLAP`        |
| Linux   | `~/.vst3`                              | `~/.clap`                              |

The macOS builds aren't signed, so macOS blocks them at first. After copying them, clear the
quarantine flag:

```sh
xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/"Open Guitar Tuner.vst3" ~/Library/Audio/Plug-Ins/CLAP/"Open Guitar Tuner.clap"
```

**Max for Live device** (`open-guitar-tuner-max-*.zip`, Windows and macOS): copy the
`open-guitar-tuner` folder into `Documents/Max 9/Packages`, restart Live, then drag
`devices/Open Guitar Tuner.amxd` onto an audio track. On macOS, clear the quarantine flag on the
folder the same way.

## How it works

The shared code is in `core/`:

- `core/src/pitch.rs` finds the pitch with the McLeod Pitch Method. It works out the
  normalized square difference function with an FFT-based autocorrelation, then picks the
  first strong peak. That finds the fundamental even when a harmonic is louder, which is
  common on bass. A median of recent readings keeps the needle steady.
- `core/src/analyzer.rs` keeps the most recent frame (2.5 periods of 25 Hz, so 4800 samples at
  48 kHz) and measures it 60 times a second.
- `core/src/notes.rs` turns frequencies into notes, cents and strings, and lists the tunings.

Every buffer is allocated before playback starts, so the audio thread never allocates.

The plugin is in `src/`: `lib.rs` connects the analyzer to the host, and `editor.rs` draws the
display with egui. It only measures while its window is open.

The Max for Live device is in `max/`:

- `max/src/lib.rs` is the `tuner~` Max external, built with
  [median](https://github.com/Cycling74/median). It measures on the audio thread and, each time
  it's banged, sends `note <midi> <cents> <Hz>` or `none`, plus `level` and `strings` messages.
- `max/device/display.js` draws the display in a `v8ui`.
- `max/device/build_device.py` generates `Open Guitar Tuner.amxd` from the two, with the
  script embedded, so the device can be reviewed and changed as text.

## Building

The plugins:

```sh
cargo xtask bundle tuner --release
```

This writes `target/bundled/Open Guitar Tuner.vst3` and `target/bundled/Open Guitar Tuner.clap`.

There's also a standalone app:

```sh
cargo run --release --bin tuner-standalone -- --input-device ""
```

An empty `--input-device` lists the available inputs. Pass one of the names to tune through it.

The Max for Live device, on Windows or macOS:

```sh
python max/package.py --install
```

This builds `tuner~`, regenerates the device, and copies the package into
`Documents/Max 9/Packages/open-guitar-tuner`. Restart Live after installing a new `tuner~`,
since Max only loads an external once. After changing only `display.js` or
`build_device.py`, run `python max/device/build_device.py` and drag the device in again.

## Tests

```sh
cargo test --workspace
```

The tests feed synthetic tones to the detector, including tones with a weak fundamental and
strong harmonics, and check the pitch to within a cent.

## Releases

`main` only accepts pull requests, and the Windows, Linux and macOS builds in
`.github/workflows/build.yml` must pass. Each merge to `main` publishes a release with the
plugins and the Max package attached. Its version is one patch above the newest `v*` tag
(`v0.1.0` for the first). To choose a new minor or major version, push a tag such as `v0.2.0`
on a commit in `main`: that releases it as `v0.2.0`, and later merges count on from it.

## Licence

GPL-3.0-or-later; see `COPYING`. nih-plug's VST3 bindings are GPLv3, so a VST3 build has to be
GPL-compatible.
