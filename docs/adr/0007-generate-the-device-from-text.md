---
status: proposed (pull request #1)
---

# The Max for Live device is generated from a script

Max saves a device as an `.amxd` file: a short binary header followed by the patcher as JSON. Patches saved from Max's editor make large, noisy diffs that are hard to review. We generate `Open Guitar Tuner.amxd` from `max/device/build_device.py` and `max/device/display.js` instead, so every change to the device reads as ordinary code in a pull request.

## Consequences

- Change the device by editing the script or `display.js`, then run `python max/device/build_device.py`. Edits saved from Max's editor are lost at the next build.
- The generated `.amxd` is committed, so the device can be used without running Python.
