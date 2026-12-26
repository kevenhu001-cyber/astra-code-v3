# Astracode 2 performance evidence

Date: 2026-12-27. Platform: Linux x86_64 development VM, Blood v0.0.23.

These are early engineering measurements, not final release benchmarks.

## Binary size

| Binary | Size |
|---|---:|
| CLI `astracode` | 2,998,248 bytes (2.9 MiB) |
| TUI `astracode-tui` | 3,589,256 bytes (3.4 MiB) |
| Desktop `astracode-desktop` | about 4.5 MiB plus system `libwgpu_native.so` |

## CLI startup

`astracode version`, 50 runs through Python `perf_counter`:

- mean: 1.18 ms
- p95: 3.936 ms
- min: 0.557 ms
- peak RSS in `/usr/bin/time` spot checks: about 3.0–3.2 MiB

## Current gaps

- No final long-session memory/CPU profile yet.
- No render frame-time profile for the native desktop yet.
- TUI startup currently measured only through process invocation, not an interactive terminal session.
- Release packaging may change binary size and dynamic-library behavior.
- Provider latency is dominated by network/API time and is not included in CLI startup numbers.
