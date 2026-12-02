---
status: accepted (built)
---

# McLeod Pitch Method for pitch detection

A bass's fundamental is often quieter than its second harmonic, which fools a tuner that picks the loudest FFT peak into reading an octave high. We detect pitch with the McLeod Pitch Method. It takes the first strong peak of the normalized square difference function, computed via an FFT, so it locks onto the fundamental and stays well under a millisecond per frame. A median of the last few readings steadies the needle.

## Considered Options

- **FFT peak or harmonic product spectrum:** cheap, but prone to octave errors on bass.
- **YIN:** similar accuracy, but MPM's peak picking is simpler to tune, and its NSDF has the same FFT shortcut.
- **A crate such as `pitch-detection`:** the algorithm is about 150 lines, and owning it let every buffer be allocated up front ([ADR 0004](0004-measure-on-the-audio-thread.md)).

## Consequences

- The frame must hold 2.5 periods of the lowest note, so it's sized from 25 Hz (a 5-string's low B is 30.9 Hz): 4800 samples at 48 kHz. A new note takes about 100 ms to settle.
