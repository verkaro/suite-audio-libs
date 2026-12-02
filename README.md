# suite-audio-libs

The libraries the Dexter family shares (Dexter, dexter-scape, dexter-place, dexter-foley, BRR):
audio engineering, and the plumbing every sibling had written for itself. MIT. Its plan, and
where each tool stands, is `PLAN.md`.

A tool depends on a crate by this repository's git address, pinned to a commit:

```toml
[workspace.dependencies]
as-wav = { git = "https://github.com/verkaro/suite-audio-libs", rev = "COMMIT" }
```

and, while working, patches that address to the clone beside it in a `.cargo/config.toml`
kept out of git, so a change here is live there at once:

```toml
[patch."https://github.com/verkaro/suite-audio-libs"]
as-wav = { path = "../suite-audio-libs/crates/wav" }
```

A fix goes in here, and each tool moves its pin when it's ready. Nothing is here that's only one
tool's.

## The crates

- `as-wav`: WAV written crash-safe (24-bit, 16-bit dithered, float) and read, exactly into
  `f64` if asked (64-bit float too), its other chunks kept and written back, BWF's `bext`.
- `as-flac`: FLAC written, 24-bit, with no dependencies; and read, or its header alone, through `claxon`.
  `tags`: its Vorbis comments read, and rewritten without risking the audio (a new file, checked
  against the old, journalled, renamed over).
- `as-tar`: a tar written and read as it streams (ustar, with PAX for long paths and big
  files), for packing a tool's work.
- `as-resample`: a whole sound converted to another rate, as sox's `rate -v`, its taps the
  same on every machine (through `libm`); and a stream read at any speed (`read`), as a
  sampler tunes, about 100 dB clean.
- `as-seam`: a LOOP's seam: its join, the crossfade's law matched to how alike its sides are,
  and FIND.
- `as-draw`: variation from a seed, a pure function of the seed, the voice and the pass.
- `as-tilt`: TILT, one slope in dB an octave through 1 kHz.
- `as-conv`: zero-latency convolution, the same at any block size.
- `as-measure`: a room measured by a sine sweep: the sweep and the file played in the room, the
  suite's one deconvolution, and the IR made from a recording, kept uncut with its numbers.
- `as-ir`: an IR made ready: true stereo folded, unit energy, its echoes without its direct
  sound. `numbers`: what it measures as, after ISO 3382-1 (RT, EDT, clarity, by octave).
- `as-wave`: a waveform's numbers: the lowest and highest sample a column over any span, from
  memory (with an IR's decay) or from a WAV a block at a time; a whole WAV's or FLAC's overview,
  with a cache in the tool's own folder; and, in its doc, the `view` and `wave` messages.
- `as-opening`: an opening between the outside and a room: its stops, its wall, its routes.
- `as-jack-keeper`: a JACK client of two outputs, its player on JACK's thread, its
  connections kept, reattaching to jackd; and `--sim`.
- `as-jack-capture`: a JACK client of two inputs read into a ring off JACK's thread, its
  connections kept, reattaching to jackd; it says when frames were lost or a new ring began.
- `as-jack-client`: what the suite's JACK clients do alike: opening on the server named,
  never starting one; locking memory; JACK's notices counted; the wanted connections kept, cut first, or made first when
  asked.
- `as-transport`: where JACK's transport is, read and never moved: a client of no ports and no
  sync callback, polled from a thread of its own, `None` while the server is away and
  reattaching when it returns; and a simulated clock of the same shape.
- `as-http`, `as-ws`, `as-meter`, `as-page-kit`: a tool's page: just enough HTTP, the
  WebSocket, the LED ladders' ballistics, and the skins and drawing as one script the page
  loads, with the waveform among it (`kitWave`, its window following a mark). `tools/cdp.py`
  drives a page in Falkon offscreen, for its tests.
- `as-serve`: a tool's server over the two: the listener, each connection's checks, the WebSocket
  at `/ws`, the clients and what's sent to them, a tick. A tool brings its hello, its commands, the
  words of a refusal, and what it does when a client leaves. And the servers' contract's common
  parts (`RFC-serve-contract.md`), for a tool to keep in its own state: `Who` and `May`, who a
  client is and whether it may change; `Versions`, served fully or watching only; `People`, each
  client's bookkeeping and presence; `stale` and `when`, a stale refusal's words; `Watch`, files
  changed under the server. With the `kit` feature, `kit`: a server in a thread, clients by name,
  and a transcript for a golden file.
- `as-ws::client`: the WebSocket's other end, for a panel (or anything else) talking to a
  tool's server: the handshake checked, fragments joined, pings answered, frames out masked.
- `as-loudness`: integrated loudness (BS.1770-4, gated) at any rate, its per-channel mean
  beside the standard's sum, a linked group's, true peak, and the trim to a reference.
- `as-bench`: measuring hardware against a model: known signals under a ceiling, played and
  recorded sample-locked over JACK (never connecting a port), each capture checked at once,
  and the unit's captures and a model's reduced the same way to figures, pictures as data,
  and a sitting kept to resume.
- `as-control`: a unit's controls as data: ranges, detents, fine and coarse steps on a grid
  anchored at the detent, values shown and read as text (`1.2k`, `1k2`, `+3 dB`, `330us` on a
  dial), and `check`, which a unit's tests run over its list; and `Ramp`, a setting's linear ramp
  over whole samples.
- `as-eq`: a four-band channel EQ in a console's manner: a Butterworth high-pass, shelves that
  switch to bells, two overlapping mids with proportional Q, a trim; every bell and shelf matched,
  each change crossfaded from a set run over the last 100 ms, the curve drawn from the same
  coefficients. Its ranges are the E-series channel EQ's as commonly published, not checked
  against a manual (LF 30 to 450 Hz, LMF 0.2 to 2.5 kHz, HMF 0.6 to 7 kHz, HF 1.5 to 16 kHz).
- `as-dynamics`: gain reduction for the shaping units: soft-knee gain computers fed forward and
  back, the static curve a panel draws, a feedback loop whose attack is corrected for the loop's
  gain so a step measures the dial's time at any ratio, peak and mean-square detectors, a reduction
  of none passing to the bit, and the 10 ms crossfade. Its units are modules: `deess`, a
  de-esser with a relative threshold, split (a bell exactly as deep as the reduction) or wide, and
  Listen; `opto`, an optical compressor with a light, a cell of two releases and a memory, its
  RACK voicing; `fet`, a FET compressor with an offset-tanh stage whose colour rises with the
  reduction, its RACK voicing on the 1176's figures as commonly published, not checked against a
  manual (attack 20 µs to 800 µs, release 50 ms to 1.1 s, 4, 8, 12, 20 and ALL).
- `as-biquad`: minimum-phase first- and second-order filters in `f64`, the same on every
  machine: a shelf and its exact inverse, a peak, a high-pass, a matched low-pass; any analog
  second-order section matched at DC, Nyquist and a chosen frequency, and from it a bell and
  shelves that keep their analog shape to Nyquist, each cut the boost's exact inverse; any analog
  second-order section by the bilinear transform, with second-order high- and low-passes,
  cookbook shelves and shelves with their poles at the corner, Butterworth sections, and Q
  from a bandwidth in octaves.
- `as-bands`: a sound's power in ERB-spaced bands (a Hann window of 2048 or 4096, a frame every
  10 ms), computed a piece at a time: pieces of any size give the same bits as the whole.
- `as-speech`: where a voice is speaking: voiced frames and phrases from a stem's band powers
  (`as-bands`), against the stem's own noise floor.
- `as-snapshot`: detented settings: versioned detent tables with their plain words, strict TOML
  snapshots, and an ID that's the same for any two that sound the same.
- `as-provenance`: what a processed file says about itself: a CodingHistory tag, a filename
  suffix, a sidecar log, and refusing a tool's own output.
- `as-defects`: clicks and single-sample errors found by where and how high, so they're fixed
  upstream.
- `as-envelope`: acceptance tests for a process: test signals, a synthetic corpus of
  speech-like and other sounds (including `speech`, a voice with speech's long-term spectrum,
  and `phrases`, that gated into phrases), and the measurements (tone, THD, products, nulls).
- `as-focusrite`: a Focusrite interface on the kernel's `scarlett2` driver, through its
  controls: the card's ioctls, the controls as text and a fake card from that text (the 18i20
  3rd gen's and the Clarett 2Pre's), the interface as its controls describe it (inputs, mixer,
  outputs, meters), its own switches (48V, AIR, INST, the clock, DIM and MUTE, the lines,
  standalone), a plan of mixes set on it, the mixer kept on a thread of its own, routing and
  the mixer set by hand with its inputs shared out by need, every control put back as it was
  found, and the 18i20's and the Clarett+ 8Pre's sixteen channels laid out for internal or
  external monitoring (`layout`, from vkro).
- `as-interfaces`: the audio interfaces by what they are (a USB box by its `/dev/snd/by-id`
  name, with its serial), their rates and channels at each, found again at their `hw:N`;
  whether JACK may run realtime. Only reads, under a root tests fake. No JACK.
- `as-jackd`: the JACK server itself: jackd started from settings (the interface found, setup
  commands run, its own session, a dated marker in the family's jackd log), found by
  `JACK_DEFAULT_SERVER`, watched (xruns, the graph, its going away), stopped by its pid unless a
  named client holds it, and `Dummy`, the tests' server of their own.
- `as-bay`: the patch bay's core, Warren's bay: the graph as a snapshot, bundles and their
  names, the patch syntax parsed, compiled to a plan and printed back, the matrix and its views,
  staged lines, the session and its undo, and a fake backend with its fixture format. No I/O.
  `as_bay::sheet` is a tool's patch bay over it: one bay shared by several screens, each with
  its view, its grouping and its staged lines, TO, CUT and ONLY, APPLY and UNDO, and the tool's
  own rules through a trait. It runs on the fake backend for a tool's `--sim`.
- `as-bay-jack`: the bay's JACK backend: the graph read from any `jack::Client`, a plan run
  through one, a counter of graph notices, and a backend on a client of its own (`bay`, or the
  tool's name).
- `as-localtime`: local wall-clock time through the C library, in the formats Dexter's files
  use.
- `as-rawmidi`: ALSA raw MIDI: ports found by card under `/dev/snd`, or by what a person
  names (a card's name, `hw:N,M`, a path); a port opened for writing, or for reading and
  writing, saying busy from not allowed; note on and off, program change, controllers and
  panic as bytes.
- `as-mcu`: Mackie Control: a surface's bytes to its events and back (LEDs, the motor, the
  ring), a table only where a device differs (the FaderPort V2's, with its capture), a capture
  file checked, and the surface's port kept open on a thread of its own.
- `as-surface`: a surface playing a desk: the seam (`desk`: strips and a transport, each
  strip's fader law as data, `Taper::DEXTER` one of them), the surface's rules as pure
  functions (`binding`), the loop between the device and the desk (`run`), a silent desk to
  try them on (`testbed`), and one program at a time as the surface (`lock`, on a file the
  tool names).
- `as-pitch`: a tone's pitch by YIN and a staged long-lag refinement, good to a few cents from
  A0 to C8; and a frame-by-frame track for vibrato.
- `as-sfz`: an SFZ instrument written as text, its headers, opcodes and values checked.
- `as-keep`: nothing overwritten: exclusive numbered files, folders made whole before they
  appear, write-and-rename.

Where each came from is `VENDORED.md`.

## Commands

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -p CRATE NAME     # one test
BLESS=1 cargo test -p as-wav reference_files   # rewrites wav's testdata/, on purpose only
SUITE_JACK_TEST=1 cargo test -p as-jack-keeper --test dummy   # on a dummy JACK of its own
SUITE_JACK_TEST=1 cargo test -p as-transport --test dummy     # likewise
SUITE_JACK_TEST=1 cargo test -p as-jack-capture --test dummy    # likewise
SUITE_JACK_TEST=1 cargo test -p as-bench --test dummy           # likewise
SUITE_PAGE_TEST=1 cargo test -p as-page-kit --test wave         # in Falkon offscreen, scratch HOME
```

Building needs JACK2's dev package, `libjack-jackd2-dev`.
