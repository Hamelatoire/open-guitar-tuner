# Tuner

A guitar and bass tuner plugin, in VST3 and CLAP formats (plus Audio Unit on macOS), written in Rust with
[nih-plug](https://github.com/robbert-vdh/nih-plug) and egui.

<img src="docs/screenshots/plugin-bass.png" alt="The tuner set to a 4-string bass, waiting for a string to be played" width="480">

- Tunes anything from a 5-string bass's low B (31 Hz) up to the top of a guitar neck.
- Chromatic mode, or a preset tuning that shows which string you're on: standard, half step
  down, drop D, DADGAD, open G and 7-string guitar, and 4-string, 5-string and drop D bass.
- A needle from 50 cents flat to 50 cents sharp, plus a strobe that stands still when the
  string is in tune.
- Adjustable reference pitch (A4 from 415 to 466 Hz).
- Passes audio through with no added latency, or mutes the output while you tune.

## How it works

`src/pitch.rs` finds the pitch with the McLeod Pitch Method. It works out the normalized square
difference function with an FFT-based autocorrelation, then picks the first strong peak. That
finds the fundamental even when a harmonic is louder, which is common on bass. The frame is
2.5 periods of 25 Hz (4800 samples at 48 kHz), measured 60 times a second. A median of
recent readings keeps the needle steady.

`src/analyzer.rs` keeps the most recent frame and decides when to measure. `src/notes.rs`
turns frequencies into notes, cents and strings. `src/editor.rs` draws the display.
Measuring only happens while the plugin window is open, and every buffer is allocated
before playback starts, so the audio thread never allocates.

Decisions behind the design, and the alternatives that were turned down, are recorded in
[`docs/adr/`](docs/adr). Check there before changing how something works. An ADR marked
`proposed` isn't built on `main` yet.

## Building

```sh
cargo xtask bundle tuner --release
```

This writes `target/bundled/Tuner.vst3` and `target/bundled/Tuner.clap`. On Windows, copy them
to `C:\Program Files\Common Files\VST3` and `C:\Program Files\Common Files\CLAP`, or use the
installer below.

Every push to `main` and every pull request is built for Windows, Linux and macOS
(universal: Apple Silicon and Intel) by `.github/workflows/build.yml`. The bundles are
attached to each run as artifacts. A pull request that only changes the website or documentation (`site/`, `docs/`, `.claude/`,
`.github/workflows/pages.yml` or any `.md` file, such as this README or `AGENTS.md`) skips the
build steps, so its required checks pass at once.

The macOS build also has `Tuner.component`, an Audio Unit for Logic, GarageBand and other hosts
that only load Audio Units. It's the CLAP wrapped with
[clap-wrapper](https://github.com/free-audio/clap-wrapper), with the CLAP inside it, so it works
on its own. To build it on a Mac, run `./au/build.sh` after
`cargo xtask bundle-universal tuner --release`. CI checks it with Apple's `auval`.

The macOS builds aren't signed, so macOS blocks them at first. After copying them to
`~/Library/Audio/Plug-Ins/VST3`, `~/Library/Audio/Plug-Ins/CLAP` and
`~/Library/Audio/Plug-Ins/Components`, clear the quarantine flag:

```sh
xattr -dr com.apple.quarantine ~/Library/Audio/Plug-Ins/VST3/Tuner.vst3   ~/Library/Audio/Plug-Ins/CLAP/Tuner.clap ~/Library/Audio/Plug-Ins/Components/Tuner.component
```

There's also a standalone app:

```sh
cargo run --release --bin tuner-standalone -- --input-device ""
```

An empty `--input-device` lists the available inputs. Pass one of the names to tune through it.

### Installing on Windows with the wizard

Download `open-guitar-tuner-<version>-windows-setup.exe` from the
[latest release](https://github.com/Hamelatoire/open-guitar-tuner/releases/latest) and run it. It asks for administrator rights, then has a
checkbox for each format: VST3 goes to `C:\Program Files\Common Files\VST3` and CLAP to
`C:\Program Files\Common Files\CLAP`. Run it again to update. A host with the plugin loaded
locks its file, so close your DAW first or let the wizard close it. To remove the plugins, uninstall
Open Guitar Tuner from Settings > Apps > Installed apps.

The installer isn't signed, so SmartScreen may warn about it. Choose "More info", then "Run anyway".

To build the installer yourself, install [Inno Setup](https://jrsoftware.org/isinfo.php) 6
(`choco install innosetup` or `winget install JRSoftware.InnoSetup`), bundle the plugin, then run
`installer/windows/build.ps1`:

```powershell
cargo xtask bundle tuner --release
./installer/windows/build.ps1
```

It writes the installer to `target/installer/`. The script takes the bundle name from
`bundler.toml` and the version from `Cargo.toml`.

## Tests

```sh
cargo test --lib
```

The tests feed synthetic tones to the detector, including tones with a weak fundamental and
strong harmonics, and check the pitch to within a cent.

## Releases

To publish a [release](https://github.com/Hamelatoire/open-guitar-tuner/releases), add a label to
the pull request before merging it:

| Label           | Example         |
| --------------- | --------------- |
| `release:patch` | 0.1.4 → 0.1.5   |
| `release:minor` | 0.1.4 → 0.2.0   |
| `release:major` | 0.1.4 → 1.0.0   |

A merge without one of these labels publishes nothing. The release has the VST3 and CLAP
bundles for Windows, Linux and macOS attached, and the Audio Unit in the macOS zip. To publish a specific version, push a tag such as
`v0.2.0`. See [ADR 0008](docs/adr/0008-release-every-merge.md).

After a release, run `/update-website` in Claude Code. The skill in
`.claude/skills/update-website/` compares the site in `site/` with what the release contains, then
opens a pull request for whatever is out of date.

## Licence

GPL-3.0-or-later; see `COPYING`. nih-plug's VST3 bindings are GPLv3, so a VST3 build has to be
GPL-compatible.
