# Open Guitar Tuner

A guitar and bass tuner plugin (VST3 and CLAP) in Rust, built with nih-plug and egui. `README.md` covers the features, how to build it and the release process. `docs/adr/` records why things are the way they are: read the ADR before changing what it covers. An ADR marked `proposed` isn't built on `main`.

## Commands

```sh
cargo test --lib                      # pitch detection tests on synthetic tones
cargo xtask bundle tuner --release    # target/bundled/<name>.vst3 and .clap
cargo run --release --bin tuner-standalone -- --input-device ""
```

Check changes to the editor in a host or the standalone, since the tests only cover pitch detection.

## Rules the code depends on

- **Real-time safe `process`:** the analyzer runs on the audio thread (ADR 0004). Allocate every buffer when the sample rate is set. `assert_process_allocs` fails debug builds that allocate in `process`, so test with a debug build after touching that path.
- **Saved identities are permanent:** hosts save the parameter `#[id]`s, the `Tuning` variant `#[id]`s, `CLAP_ID` and `VST3_CLASS_ID` in users' projects. The AAX build hashes the plugin's `VENDOR` and `CLAP_ID` into its Pro Tools IDs (ADR 0011), so those are permanent too. Renaming one breaks every saved session, so add new ones beside the old ones.
- **GPL-3.0-or-later:** nih-plug's VST3 bindings are GPLv3 (ADR 0002). A new dependency needs a GPL-compatible licence.

## Pull requests

- `main` only accepts pull requests, and a ruleset requires the checks `Build windows`, `Build linux` and `Build macos-universal` by name. Renaming the build job in `.github/workflows/build.yml` means updating the ruleset.
- A merged pull request publishes a release only when it has a `release:patch`, `release:minor` or `release:major` label (ADR 0008). Leave the label to the user unless they name one.
- Commit with the GitHub noreply address. The repository is public, so personal email addresses, local paths and credentials stay out of commits.
- Stage files by exact path.
- Show visible changes with screenshots in the pull request description. For changes with nothing visible, say so instead.
- After a release, `/update-website` brings `site/` up to date with it.
