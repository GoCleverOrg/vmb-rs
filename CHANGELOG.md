# Changelog

All notable changes to the `vmb-rs` workspace will be documented in this
file. The format is based on [Keep a Changelog](https://keepachangelog.com),
and this project adheres to [Semantic Versioning](https://semver.org).

## [0.4.0]

### Added

- Typed GenICam feature access on `VmbRuntime`: `feature_info`,
  `get_/set_feature_{int,float,bool,enum,string}`, `feature_int_range`,
  `feature_float_range` and `feature_enum_entries` (available entries
  only), implemented in `vmb-ffi` and `vmb-fake`.
- `Camera::feature`, `Camera::set_feature` (coerces the value to the
  feature's type), `Camera::feature_range`, `Camera::feature_info`,
  `Camera::run_command` and `Camera::is_capturing`.
- `FeatureType`, `FeatureValue`, `FeatureRange`, `FeatureInfo` and
  `VmbError::FeatureType`.
- `Frame::status` (`FrameStatus`) and `Frame::camera_timestamp` (the
  camera's `VmbFrame_t.timestamp`), with `Frame::with_status`,
  `Frame::with_camera_timestamp` and `Frame::is_complete`.
- `Camera::start_capture_all`, which delivers every frame the SDK
  returns, incomplete ones included.
- `vmb-fake`: `define_feature`, `define_feature_with_range`,
  `define_read_only_feature`, `define_command`, `feature_value` and
  `deliver_frame_with_status`; new `FakeCall` and `Method` variants for
  feature calls.

### Changed — breaking

- `VmbRuntime` gained the feature methods above; out-of-tree adapters
  must implement them.
- The `vmb-ffi` frame trampoline now hands every frame to the callback
  with its status. `Camera::start_capture` keeps its contract by
  filtering to complete frames.

## [0.3.0] — unreleased

### Changed — breaking

- `vmb-sys` now loads `libVmbC` at runtime via [`libloading`] rather than
  linking against it at build time. `cargo build --workspace` succeeds on
  any host, with or without the Vimba X SDK installed; missing-SDK
  conditions surface at runtime as `VmbLoadError` / `VmbError::LoadFailed`.
- `VmbFfiRuntime::new()` now returns `Result<Self, VmbError>` (previously
  infallible). It calls `VmbApi::load()` internally and propagates
  `VmbError::LoadFailed { .. }` when `libVmbC` is unavailable.
- `vmb::real()` is fallible for the same reason. Callers that previously
  relied on the infallible signature (`vmb::real()` returning
  `Result<_, VmbError::AlreadyStarted>` only) must handle the new
  `VmbError::LoadFailed` variant.
- The `sdk` Cargo feature has been deleted from `vmb-sys`, `vmb-ffi`, and
  `vmb`. Dependents should remove any `--features sdk`,
  `features = ["sdk"]`, or `vmb-ffi/sdk` references. The `vmb`/`vmb-ffi`
  crates now always expose their full API.

### Added

- `vmb_sys::VmbApi` — runtime-loaded handle containing one function
  pointer per VmbC entry point. Exposed as `pub` fields so test code can
  construct mocks without loading a real library via
  `VmbFfiRuntime::with_api`.
- `vmb_sys::VmbLoadError` — library-open and symbol-resolution errors.
- `vmb_core::VmbError::LoadFailed { message: String }` — runtime loader
  failure surfaced through the domain error type.
- `VmbFfiRuntime::with_api(Arc<VmbApi>)` — test-only constructor that
  accepts a caller-supplied `VmbApi` (e.g. built from mock function
  pointers) without loading a shared library.

### Removed

- `vmb-sys/build.rs` (runtime loading means no linker directives).
- `links = "VmbC"` from `vmb-sys/Cargo.toml`.
- `[features] sdk = []` from `vmb-sys`, `vmb-ffi`, and `vmb`.
- `--exclude-features sdk` from `.github/workflows/ci.yml` and `Makefile`.

[`libloading`]: https://crates.io/crates/libloading

## [0.2.1] — 2026-04-15

Non-breaking patch release. **FakeVmbRuntime API extension; no
breaking changes.** Existing consumers continue to compile and pass
tests without source changes.

### Added

- `FakeVmbRuntime::pre_open_camera(id) -> CameraHandle` — scenario
  hook that places the fake into the "camera already open" state
  without running through the `VmbRuntime::open_camera` code path
  (no `FakeCall` recorded, failure injection not consulted). Closes
  an `open_and_start`-shaped guard gap identified in mira#112 so
  consumer tests can drive both states of
  `if state.cameras.contains_key(id) { return Ok(()) }` and detect
  the `delete !` mutant.

## [0.2.0] — unreleased

### Changed — breaking

- The workspace has been split into four crates. `vmb` is now a thin
  facade over `vmb-core` (domain + ports) and `vmb-ffi` (production
  adapter). A new `vmb-fake` crate ships an in-memory adapter for
  downstream unit tests.
- `VmbSystem`, `Camera`, and `DiscoveryRegistration` are now generic
  over the `VmbRuntime` trait. Call sites that named any of these types
  concretely need updating — see the migration section below.
- `VmbSystem::startup()` now takes a `VmbRuntime` argument. Use
  `vmb::real()` for the shorthand that wires the production FFI
  adapter; use `VmbSystem::startup(my_runtime)` for custom or test
  runtimes.
- `Camera::list()` and `Camera::open(id)` are gone. Use
  `system.list_cameras()` and `system.open_camera(id)` instead.
- `vmb::register_camera_discovery(cb)` is gone. Use
  `system.register_discovery(cb)` instead.
- The `Camera`, `VmbSystem`, and `DiscoveryRegistration` types no
  longer carry raw FFI pointers in their public state; all SDK handles
  live inside the FFI adapter.

### Added

- `VmbRuntime` trait + `FrameCallback` / `DiscoveryCallback` wrapper
  types in `vmb-core`.
- `VmbFfiRuntime` production adapter in `vmb-ffi` (links against
  `libVmbC`).
- `FakeVmbRuntime` in `vmb-fake` with programmable failure injection
  (`fail_nth`, `fail_next`), synchronous callback delivery
  (`emit_discovery`, `deliver_frame`), and a call log (`calls()`).
- Complete mira-parity developer infrastructure: `Makefile` with
  `rust-{fmt,clippy,deny,shear,typos,taplo,lint,test,nextest,
  test-features,mutants*}` targets, `.cargo/mutants.toml`,
  `.config/nextest.toml`, `mutants-bench.sh` harness,
  `[profile.mutants-bench]`, `rustfmt.toml` + `clippy.toml` +
  `deny.toml` + `_typos.toml` + `.taplo.toml` + `rust-toolchain.toml`.
- CI gains `feature-powerset`, `toml-lint`, `deny`, `shear`, and
  `mutants` jobs.
- Extensive unit tests in `vmb-core/tests/` against the fake — mutation
  score on the domain layer is **100 %** (74/74 caught, 17 unviable).

### Removed

- The process-global `STARTED: AtomicBool` in `vmb` (replaced by a
  per-runtime flag in `vmb-ffi`).
- `TrampolineContext` and the frame/discovery `extern "C"` trampolines
  from `vmb/src/` (moved to `vmb-ffi/src/trampoline.rs`).
- The `vmb::error::cstr_to_owned` helper from the public `vmb` surface
  (internal to `vmb-ffi` now).

### Migration from 0.1.x

```rust,ignore
// 0.1.x
use vmb::{Camera, VmbSystem};
let _system = VmbSystem::startup()?;
let cameras = Camera::list()?;
let mut camera = Camera::open(&cameras[0].id)?;
let _reg = vmb::register_camera_discovery(|ev| { /* ... */ })?;
```

```rust,ignore
// 0.2.0
use vmb::{Camera, VmbSystem};
let system = vmb::real()?;                        // or VmbSystem::startup(custom_runtime)
let cameras = system.list_cameras()?;
let mut camera = system.open_camera(&cameras[0].id)?;
let _reg = system.register_discovery(|ev| { /* ... */ })?;
```

If you keep concrete `Camera` / `VmbSystem` types in your own type
signatures, use the `RealVmbSystem` alias:

```rust,ignore
use vmb::{Camera, RealVmbSystem, VmbFfiRuntime};

struct MyApp {
    system: RealVmbSystem,
    camera: Camera<VmbFfiRuntime>,
}
```

## [0.1.0] — 2025-xx-xx

Initial release — safe RAII wrapper over `libVmbC` with camera
enumeration, capture, and hot-plug discovery.
