---
status: rejected

Rejected: the Max for Live device was dropped before release. The max/ folder, its build steps and the tuner~ external were removed. 	uner-core stays, since the plugin uses it.
---

# A Max for Live device for Ableton's device view

Ableton Live only draws its own devices and Max for Live devices in the device view. Every VST3 or CLAP plugin gets an empty box and a floating window. To have the tuner drawn in the device chain, we're adding a Max for Live device beside the plugin rather than replacing it. Pitch detection moves into a `tuner-core` crate with no plugin-framework dependencies. A `tuner~` Max external, built in Rust with Cycling '74's [median](https://github.com/Cycling74/median), uses that crate, so both versions read pitch identically. The display is a `v8ui` script embedded in the device.

## Considered Options

- **Max's built-in `fzero~`:** no external to build, but less dependable on low bass notes, and the two versions would read differently.
- **A separate repository for the device:** it would need `tuner-core` as a git dependency with versions kept in step, for no gain while one person maintains both.

## Consequences

- The device only works in Live with Max for Live. The plugin stays the version for every other DAW.
- `tuner~` has to be built for Windows and for macOS (Apple Silicon and Intel, signed ad hoc). The Max SDK doesn't exist for Linux, so there's no Linux device.
- `tuner-core` can't use nice-plug's `Enum` derive, so the plugin's Tuning parameter is an `IntParam` that shows tuning names. New tunings must go at the end of `Tuning::ALL`, because hosts and Live Sets save the position.
- Users install a Max package into `Documents/Max 9/Packages` until the device is frozen with its external embedded.
