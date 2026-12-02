---
status: accepted (built)
---

# Pitch is measured on the audio thread

Audio software usually keeps analysis off the audio thread. We measure on it, 60 times a second, because each measurement is one small FFT, and doing it in place avoids a ring buffer and a worker thread between the audio and the display. It stays real-time safe because the analyzer allocates everything when the sample rate is set, and nice-plug's `assert_process_allocs` fails debug builds that allocate during `process`. The plugin only measures while its window is open.

## Consequences

- Nothing added to the analyzer's per-sample or per-frame path may allocate, lock or block.
- If analysis grows expensive (a bigger frame, more algorithms), it should move to a background thread.
