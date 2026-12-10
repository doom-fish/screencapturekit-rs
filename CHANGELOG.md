# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [12.0.2] - 2026-12-09

### Fixed

- `dirty_rects()` and `frame_info()` read `CGRect` dictionaries. They still accept the `NSValue` form ([#174](https://github.com/doom-fish/screencapturekit-rs/issues/174)).

### Changed

- The egui examples use eframe 0.38.

## [12.0.1] - 2026-12-02

### Fixed

- A binary in another package that uses this crate now starts on Apple silicon with the default deployment target. Before, it stopped at launch with `Library not loaded: @rpath/libswift_Concurrency.dylib`, because the rpaths of the build script apply only to the targets of this package. The Swift bridge now calls the completion-handler forms of the `SCStream` start, stop and update methods. It no longer uses the Swift concurrency library ([#171](https://github.com/doom-fish/screencapturekit-rs/issues/171)).
- The build script no longer adds the `usr/lib/swift/macosx` directory of the Xcode toolchain as an rpath. That directory does not contain the Swift runtime libraries. The build script still searches it for the static Swift compatibility libraries ([#171](https://github.com/doom-fish/screencapturekit-rs/issues/171)).
- The README tells how to build an `x86_64` binary for macOS 12.3. With the default `x86_64` target, macOS 10.12, the binary loads the Swift runtime through `@rpath` and stops at launch ([#171](https://github.com/doom-fish/screencapturekit-rs/issues/171)).

## [12.0.0] - 2026-11-21

### Changed

- The public Core Graphics, Core Media and Core Video types use apple-cf 0.12.
- The symbol check inspects the specified archive and rejects inspection errors. The development dependencies use patched versions.

## [11.1.2] - 2026-11-02

### Fixed

- A screenshot that ScreenCaptureKit completes with neither a result nor an error, as `SCScreenshotManager::capture_image_in_rect` does while the display sleeps, now returns an error instead of crashing the process. The Swift bridge calls the completion-handler forms of the `SCScreenshotManager` capture methods instead of their async imports, which trap on that completion ([#164](https://github.com/doom-fish/screencapturekit-rs/issues/164)).
- A request for shareable content that ScreenCaptureKit completes with neither content nor an error now gives an error. Before, the process stopped. The Swift bridge now calls the completion-handler forms of the `SCShareableContent` methods ([#164](https://github.com/doom-fish/screencapturekit-rs/issues/164)).

## [11.1.1] - 2026-10-26

### Fixed

- Build the Swift bridge with the default SwiftPM build engine and use its reported product directory.

## [11.1.0] - 2026-10-24

### Added

- Added `AsyncSCShareableContent::get_unbounded`, `AsyncSCShareableContentOptions::get_unbounded`, and `AsyncSCStream::start_capture_unbounded`.

### Fixed

- A timed-out `AsyncSCStream` cannot restart. The bridge stops a late native start before it releases the stream.

## [11.0.1] - 2026-10-23

### Fixed

- The Swift bridge now supports macOS 12.3. Audio capture reports unavailable before macOS 13.0.

## [11.0.0] - 2026-09-24

### Security

- `SCStreamConfiguration`, `SCRecordingOutputConfiguration` and
  `SCScreenshotConfiguration` are mutable Objective-C objects, and the bridge
  handed the caller's own object to work that outlives the call: the `Task`
  behind every screenshot and `update_configuration` (which keeps running after
  a synchronous wait times out or an async future is dropped) and the
  framework objects behind `SCStream::new` and `SCRecordingOutput::new`. The
  async futures don't borrow the configuration, so safe code could mutate it
  while ScreenCaptureKit read it on another thread; for
  `SCScreenshotConfiguration.contentType`, an `assign` property, that could
  read a freed object. ScreenCaptureKit now always gets a private copy.
- CI: every action is pinned to a commit SHA, the release jobs check out
  without persisted credentials and give the automatic token only
  `contents: read`, and the release-PR job no longer receives the crates.io
  token.

### Fixed

- `SCStream::identity` built its `StreamIdentity` with
  `NonZeroUsize::new_unchecked` although no constructor rejected a null native
  stream. The constructors now check the pointer once and report
  `SCError::NullPointer`.
- Process aborts in the Swift bridge: `Int32(_:)` conversions of
  `NSError.code`, `SCDisplay.width`/`height` and `SCWindow.windowLayer`, the
  `UInt32(len)` and offset arithmetic of the batched shareable-content string
  buffers, and the `UInt32(_:)` conversion of picker `excludedWindowIDs`.
- A large `SCREENCAPTUREKIT_COMPLETION_TIMEOUT_SECS` made every async call
  panic with "overflow when adding duration to instant"; an unrepresentable
  deadline now means no deadline.
- Panics on an ordinary unsupported system: the picker, recording and
  screenshot configuration constructors, `SCContentFilterBuilder::build`
  without a display or window, and the `Default` impls built on them. See
  Changed.
- Inputs that were silently ignored, sometimes with only an `eprintln!`:
  string setters with an interior NUL byte, non-UTF-8 output paths, output
  handlers that `ScreenCaptureKit` refused, and picker operations below
  macOS 14. See Changed.
- The `cm` audio views come from apple-cf 0.11, which checks each buffer's
  pointer and length against the contiguous block buffer; the removed Swift
  audio bridge clamped every buffer to the whole block-buffer length.
- Live capture tests run only when `SCREENCAPTUREKIT_LIVE_TESTS=1` is set, so
  a plain `cargo test` never captures the screen, and even then they check
  `CGPreflightScreenCaptureAccess` and skip without Screen Recording
  permission instead of raising the permission prompt or failing. The live
  recording tests write under `target/tmp`.
- The build script, and the Tauri example's, no longer add the toolchain's
  Swift 5.5 back-deployment directory (`usr/lib/swift-5.5/macosx`) to the
  rpath. It pointed into Xcode, so it never made back-deployment work on
  users' machines, and the bridge's macOS 13 minimum doesn't need it: binaries
  resolve `@rpath/libswift_Concurrency.dylib` through `/usr/lib/swift`.
- Mismatched integer widths across the Swift boundary, where the callee read
  the undefined upper half of a 32-bit argument register on arm64:
  the presenter overlay privacy alert setter and getter took and returned a
  Swift `Int` where Rust passed and read an `i32`, and the raw
  `cm::ffi::cv_pixel_buffer_{lock,unlock}_base_address` declarations passed
  `u32` flags to apple-cf exports that take `UInt64`. The presenter overlay
  exports now use `Int32`; the setter rejects raw values that are not a known
  `SCPresenterOverlayAlertSetting` instead of ignoring them, and the getter
  hands the raw value to Rust instead of mapping unknown values to `System`.
- Values ScreenCaptureKit reports that this crate doesn't know were replaced
  by a default: `capture_dynamic_range` read them as `SDR`,
  `capture_resolution_type` as `Automatic`, the filter and content-info
  `style` as `None`, `stream_type` as `Window`, `MetalTexture::pixel_format`
  as `BGRA8Unorm`, the screenshot `display_intent` and `dynamic_range` as
  `None`, and `frame_status` as "no status". The bridge also handed samples of
  an output type it doesn't know to the audio handlers, and truncated frame
  status values, so a large one could alias a known status. See Changed.
- Setters for properties that need a newer macOS than the running one
  silently did nothing: every `SCStreamConfiguration` property that needs
  macOS 14.0, 14.2 or 15.0 and `SCContentFilterBuilder::with_include_menu_bar`
  (14.2). `from_preset` returned a configuration without the preset before
  macOS 15, and used `CaptureHDRStreamLocalDisplay` instead of the macOS 26
  HDR10 recording preset before macOS 26. See Changed.
- Docs: `SCStream` had lost its rustdoc to `StreamIdentity`; the coverage
  files were a v3.1.1 snapshot against an SDK that is no longer installed
  (they now measure 11.0.0 against the macOS 26.5 and 27.0 SDKs and say what
  the numbers mean); the README tied the `audio-input` entitlement to system
  audio instead of microphone capture and pointed at files that don't exist.

### Changed

- **Breaking:** requires `apple-cf >=0.11, <0.12` and
  `apple-metal >=0.10, <0.11`. Their breaking changes reach callers through the
  re-exported `cg`, `cm`, `cv`, `dispatch_queue` and `apple_metal` modules; for
  example `CMBlockBuffer::as_slice` and `cursor_ref` are `unsafe`.
- **Breaking:** `cm::{AudioBuffer, AudioBufferList, AudioBufferListRaw,
  AudioBufferRef, AudioBufferListIter}` are apple-cf's types, and
  `sample.audio_buffer_list()` is apple-cf's inherent
  `CMSampleBuffer::audio_buffer_list`, returning
  `Result<AudioBufferList, i32>`. The buffers are read-only.
- **Breaking:** `SCStream::new`, `SCStream::new_with_delegate` and
  `AsyncSCStream::new` return `SCResult<Self>`. `AsyncSCStream::new` also
  returns the output-handler registration error instead of a stream whose
  queue is already closed.
- **Breaking:** `SCContentFilterBuilder::build` returns
  `SCResult<SCContentFilter>` (`SCError::InvalidConfiguration` without a
  display or window).
- **Breaking:** `SCContentSharingPickerConfiguration::new` and
  `default_from_system`, `SCContentSharingPicker::default_configuration`,
  `SCRecordingOutputConfiguration::new` and `SCScreenshotConfiguration::new`
  return `Result<_, SCError>` with `SCError::FeatureNotAvailable` on an older
  macOS.
- **Breaking:** `SCStreamConfiguration::{set,with}_color_space_name`,
  `{set,with}_color_matrix`, `{set,with}_stream_name` and
  `{set,with}_microphone_capture_device_id`,
  `SCScreenshotConfiguration::{set,with}_file_path` and `with_content_type`,
  `SCRecordingOutputConfiguration::with_output_url` and
  `SCContentSharingPickerConfiguration::set_excluded_bundle_ids` return a
  `Result` (`InteriorNulError`, `InvalidScreenshotPath` or
  `InvalidOutputPath`) and leave the configuration unchanged on error.
- **Breaking:** `SCStream::add_output_handler` and
  `add_output_handler_with_queue` return `Result<usize, SCError>` instead of
  `Option<usize>`, `remove_output_handler` returns `Result<bool, SCError>`, and
  `AsyncSCStream::add_output_type` returns `Result<(), SCError>` instead of
  `bool`.
- **Breaking:** `SCContentSharingPicker::add_observer` returns
  `Result<SCPickerSubscription, SCPickerConfigurationError>`, and `present`,
  `present_using_style`, `present_for_stream`,
  `present_for_stream_using_style`, `set_active` and
  `set_maximum_stream_count` return `Result<(), SCPickerConfigurationError>`.
- **Breaking:** a configuration handed to a stream, recording output,
  configuration update or screenshot is copied, so later changes to it no
  longer reach that work; use `update_configuration` to change a running
  stream.
- **Breaking:** `SCStreamConfiguration::set_presenter_overlay_privacy_alert_setting`
  returns `SCResult<&mut Self>`, `with_presenter_overlay_privacy_alert_setting`
  returns `SCResult<Self>` and `presenter_overlay_privacy_alert_setting`
  returns `SCResult<SCPresenterOverlayAlertSetting>`. Where the property
  doesn't exist (before macOS 14) they return `SCError::FeatureNotAvailable`
  instead of ignoring the value or reporting `System`, and the getter returns
  `SCError::UnknownValue` for a raw value this crate doesn't know.
- **Breaking:** the raw `cm::ffi::cv_pixel_buffer_lock_base_address` and
  `cv_pixel_buffer_unlock_base_address` declarations take `u64` flags, matching
  apple-cf's exports.
- **Breaking:** getters of values ScreenCaptureKit may extend report an unknown
  value instead of a default. `SCStreamConfiguration::capture_dynamic_range`
  and `capture_resolution_type`, `SCContentFilter::style` and `stream_type`,
  `SCShareableContentInfo::style` and `SCScreenshotConfiguration::display_intent`
  and `dynamic_range` return an `SCResult`: `SCError::UnknownValue` for a value
  this crate doesn't know, and `SCError::FeatureNotAvailable` where the
  property doesn't exist yet. `MetalTexture::pixel_format` returns
  `Result<MetalPixelFormat, MetalError>` (`MetalError::UnknownPixelFormat`).
- **Breaking:** `SCFrameStatus` has an `Unknown(i32)` variant, so matches need
  an arm for it and `raw()` replaces `as i32`; `SCFrameStatus::from_raw`
  returns `Self`, and `frame_status()` returns `None` only when a sample has no
  status.
- **Breaking:** `From<i32>` for `SCShareableContentStyle` and `SCStreamType`,
  which mapped unknown values to `None` and `Window`, is replaced by
  `from_raw(i32) -> Option<Self>`.
- **Breaking:** the setters of `SCStreamConfiguration` properties that need
  macOS 14.0, 14.2 or 15.0 return `SCResult<&mut Self>`, and their builders
  `SCResult<Self>`, with `SCError::FeatureNotAvailable` on an older system:
  `should_be_opaque`, `ignores_shadow_display_configuration`,
  `preserves_aspect_ratio`, `capture_resolution_type`,
  `ignores_shadows_single_window`, `includes_child_windows`,
  `captures_shadows_only`, `captures_microphone`,
  `microphone_capture_device_id`, `stream_name`, `capture_dynamic_range`,
  `shows_mouse_clicks`, `ignores_shadows_display`, `ignore_global_clip_display`
  and `ignore_global_clip_single_window`, plus
  `clear_microphone_capture_device_id`. `set_stream_name` and
  `set_microphone_capture_device_id` report an interior NUL byte as
  `SCError::InvalidConfiguration` instead of `InteriorNulError`.
- **Breaking:** `SCStreamConfiguration::from_preset` returns `SCResult<Self>`
  (`SCError::FeatureNotAvailable` before macOS 15, or before macOS 26 for
  `CaptureHDRRecordingPreservedSDRHDR10`), and `SCContentFilterBuilder::build`
  returns `SCError::FeatureNotAvailable` when `with_include_menu_bar` was used
  before macOS 14.2.
- **Breaking:** the raw `ffi` declarations of those setters and getters changed
  to match: the setters return `bool`, the enum getters write through an
  `*mut i32` and return `bool`, and `cm::ffi::cm_sample_buffer_get_frame_status`
  does the same.
- `rust-version` is 1.82 (was 1.76, which the crate's use of `offset_of!`
  already contradicted).

### Added

- `SCStreamErrorCode::InsufficientStorage` (-3822) and `NotSupported`
  (-3823) from the macOS 27 SDK.
- `SCPresenterOverlayAlertSetting::from_raw`, which returns `None` for an
  unknown raw value, and the same `from_raw` on `SCCaptureDynamicRange`,
  `SCCaptureResolutionType`, `SCShareableContentStyle`, `SCStreamType`,
  `SCScreenshotDisplayIntent` and `SCScreenshotDynamicRange`.
- `SCError::UnknownValue { type_name, raw }`, `MetalError::UnknownPixelFormat`,
  `SCFrameStatus::raw`, and `From<InteriorNulError> for SCError`.

### Removed

- **Breaking:** the `try_*` twins of the now-fallible APIs:
  `SCContentFilterBuilder::try_build`,
  `SCContentSharingPickerConfiguration::try_new`,
  `SCRecordingOutputConfiguration::try_new`, `try_set_color_space_name`,
  `try_set_color_matrix`, `try_set_stream_name`,
  `try_set_microphone_capture_device_id`, `try_with_output_url`,
  `try_set_file_path` and `SCStream::try_remove_output_handler`.
- **Breaking:** the `Default` impls of `SCContentSharingPickerConfiguration`,
  `SCRecordingOutputConfiguration` and `SCScreenshotConfiguration`.
- **Breaking:** deprecated aliases: the pre-1.5 `SCContentFilterBuilder` and
  `SCShareableContentOptions` builder names, `CMSampleBufferExt::image_buffer`,
  `utils::completion::abandoned_context_count`, and
  `SCStreamDelegateTrait::stream_did_stop`, which the stream engine had not
  called since 8.0.
- **Breaking:** `CMSampleBufferExt::audio_buffer_list` and
  `unsafe AudioBufferList::data_mut`, replaced by apple-cf's read-only views.
- **Breaking:** the unused raw `ffi::sc_shareable_content_get_sync`
  declaration and its Swift export.
- **Breaking:** raw declarations that could not work:
  `cm::ffi::cv_pixel_buffer_pool_*`, which no bridge exports, so any use
  failed to link (use `cv::CVPixelBufferPool`), and
  `ffi::dispatch_queue_create(label, qos)`. Since apple-cf renamed its export
  to `acf_dispatch_queue_create`, that declaration bound the system
  `dispatch_queue_create(label, attr)` and passed its integer as the attribute
  pointer (use `dispatch_queue::DispatchQueue::new`).

## [10.0.3](https://github.com/doom-fish/screencapturekit-rs/compare/v10.0.2...v10.0.3) - 2026-09-07

### Fixed

- Serialized live capture integration tests so concurrent audio streams do not
  race for the runner's capture resources.
- Made the asynchronous timeout test await its wake signal instead of assuming
  a fixed scheduler delay.

## [10.0.2](https://github.com/doom-fish/screencapturekit-rs/compare/v10.0.1...v10.0.2) - 2026-09-07

### Changed

- Updated the example and test dependencies to `pollster 1`, `wgpu 30`, and
  `eframe 0.36`, including the required WGPU surface and egui panel API
  migrations.

### Fixed

- Updated the Tauri example for nested `CGRect` fields and library-crate
  imports, and included the app icon required by Tauri code generation.

## [10.0.1](https://github.com/doom-fish/screencapturekit-rs/compare/v10.0.0...v10.0.1) - 2026-09-07

### Fixed

- Updated the `CMTime` equality regression to follow Core Media comparison
  semantics for invalid values.

## [10.0.0](https://github.com/doom-fish/screencapturekit-rs/compare/v9.0.1...v10.0.0) - 2026-09-07

### Changed (breaking)

- [**breaking**] Audio descriptors are immutable: `AudioBufferList::get_mut`
  and `AudioBuffer::data_mut` were replaced by owner-tied
  `unsafe AudioBufferList::data_mut(index)`.
- [**breaking**] Safe Metal uploads now take initialized byte slices through
  `create_buffer_with_bytes`; generic `create_buffer_with_data` is `unsafe`.
  Indexed setters and command/encoder lifecycle operations return
  `Result<_, MetalError>`.
- [**breaking**] Repeating picker events carry
  `Option<StreamIdentity>`. Picker configuration setters return
  `Result<(), SCPickerConfigurationError>`, require the process main thread,
  and never enqueue a mutation after reporting failure.
- [**breaking**] Finalized apple-cf contracts are integrated:
  `CMSampleBufferExt::pixel_buffer()` returns the specific lockable
  `CVPixelBuffer`, raw adoption and locked byte views use explicit unsafe
  contracts, byte views return `Option`, and `CVPixelBufferLockFlags::bits()`
  exposes native-width flags.
- Raised in-family requirements to `apple-cf >=0.10, <0.11` and
  `apple-metal >=0.9, <0.10`.

### Fixed

- Snapshot picker configurations before deferred presentation, preserve
  stream identity in repeating callbacks, invalidate subscription activity
  during bulk removal, and avoid deactivating a newly registered observer
  session during stale cleanup.
- Validate Metal descriptor and encoder indices on both sides of the Swift
  boundary, share lifecycle state across retained command/encoder clones, and
  automatically end the final dropped encoder.
- Decode dirty rectangles from their documented `NSValue` representation,
  preserve all `CMTime` fields when constructing image samples, and normalize
  video-range chroma across 16...240 in the built-in YCbCr shader.
- Transfer synchronization clocks with an owned retain before adopting them
  through `apple-cf`.

## [9.0.1](https://github.com/doom-fish/screencapturekit-rs/compare/v9.0.0...v9.0.1) - 2026-08-31

The first published v9 release. 9.0.0 was tagged but never reached crates.io,
so everything listed under 9.0.0 below ships here — upgrade from 8.0.1 by
reading that section.

### Fixed

- The crate-level "Dynamic Stream Updates" doctest no longer fails to compile
  under default features. It calls `SCStream::update_configuration`, which 9.0.0
  gated behind `macos_14_0`.

## [9.0.0](https://github.com/doom-fish/screencapturekit-rs/compare/v8.0.1...v9.0.0) - 2026-08-31

### Added

- Repeating content-picker observers:
  `SCContentSharingPicker::add_observer` returns an `SCPickerSubscription` that
  keeps delivering `SCPickerEvent`s until it is dropped, plus
  `remove_all_observers`, the standalone `present` / `present_using_style` /
  `present_for_stream` / `present_for_stream_using_style` entry points,
  `set_default_configuration`, `default_configuration`,
  `set_configuration_for_stream`, and `deactivate`. This is what makes
  `SCContentSharingPickerConfiguration::allows_changing_selected_content`
  usable: Apple re-invokes the observer on every re-selection, and the one-shot
  `show*()` helpers (unchanged) deliberately latch after the first event.

- One-shot picker sessions now detach their observer, clear
  `SCContentSharingPicker.isActive` when nothing else needs it, and unwind the
  temporary `NSApplication` activation-policy promotion they take out for
  non-UI host processes. The promotion is reference counted, so the process no
  longer keeps a stray Dock icon for its lifetime.

- Getters for every `SCScreenshotConfiguration` property:
  `width`, `height`, `shows_cursor`, `source_rect`, `destination_rect`,
  `ignore_shadows`, `ignore_clipping`, `include_child_windows`,
  `display_intent`, `dynamic_range`, and `file_path`, plus
  `without_file_path` to clear a configured output path.

- `AudioInputDevice::list_with_default` — the device list and the index of the
  default device from one discovery pass.

- `SCShareableContent::current_process_is_available`.

- Runtime availability probes and fallible constructors for content-picker and
  recording configurations (`try_new`), so binaries built with newer feature
  flags fail predictably on older macOS releases.

### Changed

- [**breaking**] `SCScreenshotOutput::file_url() -> Option<String>` is now
  `SCScreenshotOutput::file_path() -> Option<PathBuf>`, read through an owned
  bridge string. The old form used a fixed 4 KiB buffer and could silently
  truncate long paths.

- [**breaking**] `SCScreenshotConfiguration::with_file_path` now takes
  `impl AsRef<Path>` instead of `&str`. `&str` call sites are unchanged. Use
  `try_set_file_path` to detect non-UTF-8 paths or interior NUL bytes instead
  of having the call silently target a different path.

- [**breaking**] Recording codecs and file types are now open, string-backed
  identifiers rather than closed integer enums. Known associated constants
  remain (`H264`, `HEVC`, `MP4`, `MOV`, and others); use `identifier()` and
  `from_identifier()` for values added by newer macOS releases.

- [**breaking**] Removed the nonfunctional `SCContentFilter` content-rectangle
  setters and builder option. Apple's `contentRect` is read-only; crop with
  `SCStreamConfiguration::with_source_rect`. `includeMenuBar` is now set only
  while building via `SCContentFilterBuilder::with_include_menu_bar`, keeping
  built filters immutable and thread-safe.

- [**breaking**] Recording delegates now require `Sync` in addition to `Send`,
  allowing callbacks to run without a re-entrancy-deadlocking mutex.

- [**breaking**] `AudioBuffer`'s fields are private and read through accessors
  that validate the descriptor. Mutable access is now `unsafe fn data_mut`,
  because the caller must guarantee the sample buffer outlives the slice and
  that no other alias exists. The old public fields let safe code build slices
  past the end of the audio block.

- [**breaking**] Incomplete build-SDK stub mode, including the
  `SCREENCAPTUREKIT_ALLOW_STUBBED_BUILD` escape hatch, was removed. Requested
  `macos_*` APIs must exist in the selected Xcode SDK.

- [**breaking**] `SCShareableContent::current_process` now returns
  `SCError::FeatureNotAvailable` on macOS older than 14.4. It previously fell
  back to the system-wide `SCShareableContent.excludingDesktopWindows(...)`
  query, which requires screen-recording consent and returns every window on
  the machine — the opposite of what the current-process API promises, and
  indistinguishable from a real result. Gate on the new
  `SCShareableContent::current_process_is_available()` if you need to branch.

- [**breaking**] `MetalDevice::as_apple_metal` returns a lifetime-bound
  `BorrowedAppleMetalDevice<'_>` rather than an owned `apple-metal` device. The
  previous form handed out a second owner of a device the stream configuration
  still holds.

- [**breaking**] `SCStream::update_configuration` now requires the
  `macos_14_0` feature. Apple's `SCStream.updateConfiguration(_:)` is macOS
  14.0+, and the ungated method compiled into a call that could only ever
  return an error on an older host.

- `SCStreamConfiguration::clone` and `SCContentSharingPickerConfiguration::clone`
  now produce independent configurations instead of retaining the shared Swift
  box. The old clones aliased one mutable box between handles, so a `&mut self`
  setter on one clone mutated state another clone observed through a shared
  `&` — and, since both types are `Send + Sync`, concurrently from another
  thread. A test that mutates clones on four threads segfaults against the old
  implementation.

- `AudioInputDevice::list` and `default_device` now read from a single frozen
  device-discovery pass instead of re-querying `AVCaptureDevice` for the count
  and then again for each field, which could tear across a microphone
  hot-plug (a stale count paired with fresh names, or an `is_default` flag that
  disagreed with `default_device`).

- `build.rs` compares the full `major.minor` macOS SDK version when deciding
  which `SCREENCAPTUREKIT_HAS_*` defines to pass to Swift. A major-only
  comparison accepted a 15.0 SDK for the `macos_15_2` feature. Requested APIs
  missing from the build SDK now fail early with a clear error, and SwiftPM
  scratch directories are isolated by SDK and define set so feature-order
  changes cannot link a stale bridge.

- The bridge's SC-specific CoreMedia Swift target was renamed
  `CoreMediaBridge` -> `ScreenCaptureKitCoreMediaBridge`. `apple-cf-rs`
  publishes a target with the former name and both static archives link into
  the same binary.

- The documented macOS floor is now 13.0, matching the Swift package's
  deployment target and the bridge's unguarded use of the macOS 13 audio APIs.
  It previously advertised `ScreenCaptureKit`'s own 12.3 floor.

### Fixed

- Completion and picker callbacks now use opaque token registries. Timeout,
  cancellation, duplicate delivery, or a late native callback can no longer
  dereference a reclaimed Rust allocation; async picker payloads also release
  retained native objects when their future is abandoned.

- Stream handles, delegates, and output handlers now share explicit lifetime
  state across clones. Dropping one clone no longer detaches callbacks from
  surviving handles, and all user callbacks and destructors run outside crate
  locks with panic barriers at the Swift/C boundary.

- Async sample and recording queues now track every parked consumer, unregister
  dropped futures, wake outside locks, close on terminal lifecycle events, and
  keep native capture state synchronized even when a control future is dropped.
  Async FFI completions now use the same configurable deadline as blocking
  calls, backed by one process-wide timeout worker rather than one thread per
  future. Human-driven content-picker futures remain untimed.

- A capture that failed to start no longer leaves the async sample queue
  permanently closed: a retry reopens it and clears the stale error, while a
  queue closed by a successful `stop_capture` stays closed.

- `start_capture` whose completion timed out now reissues the native start on
  the next call. It previously left `capturing` latched, so every later
  `start_capture` returned `Ok(())` without doing anything for a stream that
  had never started.

- `remove_recording_output` no longer leaves its output count inflated when the
  finalization wait times out. The native removal has already happened by that
  point, and the stale count permanently disabled the stop-and-flush path for
  the remaining outputs.

- Recording-output teardown now retains both the delegate and its output
  through finalization, releases terminal waiters before user callbacks, and
  avoids the recording-only stream stop hang. Waiting for finalization no
  longer gives up merely because `didStartRecording` has not been delivered
  yet, which reported completion while the movie was still being written.

- The picker's `show*()` entry points report an error instead of hanging when
  the host process has no main run loop to present on. They previously
  scheduled onto a main queue nobody drains, stranding the caller's callback
  context forever.

- Repeating picker observers now reclaim Rust contexts synchronously on
  unsubscribe, restore activation policy when the final session ends, and
  reject registration when Apple's main-actor precondition cannot be met.

- `SCShareableContent::snapshot()` no longer indexes zero-length scratch
  vectors, reports truncation/string-pool pressure, and associates windows to
  applications by process ID rather than unstable cross-call indices. Packing
  reads now carry provenance over the whole scratch allocation rather than over
  an empty slice.

- `AudioInputDevice::list_with_default` reports the default device's index in
  the list it returns, not its index in the unfiltered discovery snapshot.

- Audio buffer descriptors are validated, and Swift now frees descriptor arrays
  allocated by Swift.

- Frame status is decoded from its actual `NSNumber` attachment, and batched
  frame metadata now includes dirty rectangles with allocator-matched cleanup.

- Swift-to-C string copies (picker excluded bundle IDs, UTType identifiers,
  screenshot output paths, audio device IDs and names) now report a value that
  does not fit as a failure instead of silently truncating it, and reject a
  zero-sized buffer. `sc_screenshot_output_get_file_url` in particular computed
  `bufferSize - 1`, which wrote out of bounds when handed a zero-sized buffer.

- The picker's `includedWindows` / `includedDisplays` / `includedApplications`
  fast path and `SCScreenshotManager.captureImage(in:)` were gated on the
  macOS 15.0 SDK define but are macOS 15.2 APIs; building against a 15.0 SDK
  failed to compile rather than taking the fallback path. Likewise
  `SCShareableContent.getCurrentProcessShareableContent` (14.4) was gated on
  the 15.0 define.

## [8.0.1](https://github.com/doom-fish/screencapturekit-rs/compare/v8.0.0...v8.0.1) - 2026-07-18

### Other

- Avoid duplicate Swift symbols from apple-cf ([#159](https://github.com/doom-fish/screencapturekit-rs/pull/159))
- *(deps)* update bevy requirement from 0.18 to 0.19 ([#154](https://github.com/doom-fish/screencapturekit-rs/pull/154))

## [8.0.0](https://github.com/doom-fish/screencapturekit-rs/compare/v7.0.1...v8.0.0) - 2026-06-19

### Added

- *(async)* implement futures::Stream for AsyncSCStream and recording events
- *(async)* multi-output AsyncSCStream (capture A/V from one stream)
- *(async)* [**breaking**] propagate stop errors in AsyncSCStream; consolidate stop delegate
- *(async)* [**breaking**] make AsyncSCStream lifecycle methods truly async

### Fixed

- *(stream)* surface failed output-handler registration instead of dropping it silently

### Other

- *(deps-dev)* raise bitflags cap to <2.14 (fixes fresh-resolve to 2.13.0)
- *(readme)* update for v8 async API
- *(examples)* add audio+video multi-output showcase; apply rustfmt
- restore Recall.ai sponsor banner and update v6 references to v7

### Changed

- [**breaking**] `AsyncSCStream::start_capture`, `stop_capture`, `update_configuration`,
  and `update_content_filter` are now genuinely async: they return a
  `StreamControlFuture` (resolving to `Result<(), SCError>`) that you `.await`,
  instead of blocking the calling thread on a condition variable. Awaiting them
  parks the task via its `Waker` and resumes from the Swift completion callback,
  so they no longer stall single-threaded/current-thread executors. This makes
  the async surface fully waker-based and consistent with the underlying Swift
  `Task { try await … }` entry points.

  Migration: add `.await` (e.g. `stream.start_capture().await?`). For a
  blocking call, use the synchronous `SCStream` directly via
  `stream.inner().start_capture()`.

- `AsyncSCStream` now installs a stream delegate so that when `ScreenCaptureKit`
  stops the stream with an error (display disconnected, permission revoked, …)
  the sample iterator is closed — `next().await` resolves to `None` instead of
  pending forever — and the error is recorded (see `take_error`). `AsyncSCStream::new`
  likewise no longer silently swallows a failed output-handler registration: it
  closes the stream and records the error.

- The stream engine now dispatches a single canonical stop callback,
  `SCStreamDelegateTrait::did_stop_with_error`, on an error stop. It no longer
  also calls `stream_did_stop` for the same event (the previous behavior fired
  both). `StreamCallbacks::on_stop` keeps working (it is now driven by
  `did_stop_with_error`).

### Added

- `async_api::StreamControlFuture` — the `Send` future returned by the
  `AsyncSCStream` lifecycle methods.
- `AsyncSCStream::take_error` — returns the `SCError` that stopped the stream,
  if any, after `next()` reports the iterator closed.
- Multi-output async capture: `AsyncSCStream::add_output_type` registers an
  additional output type (e.g. add audio to a screen stream), and
  `AsyncSCStream::next_typed` / `try_next_typed` (plus the `NextSampleTyped`
  future) yield each sample together with its `SCStreamOutputType` so audio and
  video can be captured from one stream and told apart.
- `futures::Stream` integration (enabled by the `async` feature, via a new
  optional `futures-core` dependency): `AsyncSCStream::frames` /
  `frames_typed` and `AsyncSCRecordingOutput::events` return
  `futures_core::Stream`s (`SampleStream`, `TypedSampleStream`,
  `RecordingEventStream`) so captures plug into the `StreamExt` combinator
  ecosystem (`map`, `filter`, `take`, `for_each`, `collect`, …).

### Deprecated

- `SCStreamDelegateTrait::stream_did_stop` — `ScreenCaptureKit` only reports
  stops via `did_stop_with_error`, which is now the single source of truth;
  the engine no longer invokes `stream_did_stop`. Implement `did_stop_with_error`
  instead.

## [7.0.1](https://github.com/doom-fish/screencapturekit-rs/compare/v7.0.0...v7.0.1) - 2026-06-06

### Fixed

- resolve safety/FFI findings from deep code review

### Other

- apply rustfmt to satisfy CI formatting check
- *(deps)* update bitflags requirement from >=2.0, <2.12 to >=2.0, <2.13 ([#150](https://github.com/doom-fish/screencapturekit-rs/pull/150))

## [7.0.0](https://github.com/doom-fish/screencapturekit-rs/compare/v6.1.0...v7.0.0) - 2026-05-29

### Added

- add strided pixel render + locked IOSurface CPU view; use ffi_string helper for file_url

### Fixed

- use MaybeUninit for batch FFI scratch buffers

### Other

- cap dev-only bitflags below 2.12 to fix dispatch2 recursion overflow
- Merge ffi/wrappers: sc_retained! macro + null-checked constructors
- consolidate retain/release wrappers via sc_retained! macro and standardize null-checked constructors
- Merge ffi/picker: reclaim observer callback on replacement + consolidate one-shot trampolines
- Merge ffi/screenshot: strided pixel render + ffi_string helper for file_url

## [6.1.0](https://github.com/doom-fish/screencapturekit-rs/compare/v6.0.1...v6.1.0) - 2026-05-29

### Added

- add SCContentFilterBuilder::try_build and fix CI/release flow

### Other

- add comment to CARGO_TERM_COLOR env (no-op)

## [6.0.1] - 2026-05-20

- Clippy hygiene sweep: cleared all `-D warnings` lints across the crate. No public API change.

## [6.0.0] - 2026-05-18

### Changed

- [**breaking**] re-export `apple_cf::cm::{CMSampleTimingInfo, CMClock}` from `screencapturekit::cm`, removing the last local Core Media nominal duplicates from the public API
- widen `apple-cf` to `>=0.6, <0.10`

## [5.0.1] - 2026-05-18

### Changed

- derive `Debug` for the remaining public zero-sized helper types and add manual `Debug` impls for closure-backed delegate wrappers

## [5.0.0] - 2026-05-18

### Changed

- [**breaking**] widen `apple-cf` to `>=0.6, <0.9` and migrate all `CGRect` field access to the nested `origin`/`size` layout introduced in `apple-cf` 0.8.0
- the re-exported `apple-metal` dependency now stays on its minimal non-IOSurface surface so `apple-cf` 0.8 can resolve cleanly

## [4.0.0] - 2026-05-18

### Changed

- [**breaking**] `ScreenshotManager::capture_image` now returns `apple_cf::cg::CGImage` (was a private nominal duplicate)
- [**breaking**] `screencapturekit::cm::CMTime` is now a re-export of `apple_cf::cm::CMTime` (was a private nominal duplicate)
- both changes eliminate cross-crate type conversions for downstream consumers chaining `ScreenCaptureKit` → `ImageIO` / `VideoToolbox` / related Apple frameworks

## [3.1.4] - 2026-05-17

### Fixed

- *(async)* wrap all `extern "C"` completion callbacks in `catch_user_panic` to prevent panic UB across the FFI boundary
- *(unsafe)* add `SAFETY:` comments to `unsafe impl Send/Sync` blocks and all unsafe blocks inside FFI callbacks
- *(unsafe)* add `SAFETY:` comments to FFI-call unsafe blocks in async API impl methods
- *(docs)* correct install version in `README.md` and `src/lib.rs` (was 1/2, now 3)

## [3.1.3](https://github.com/doom-fish/screencapturekit-rs/compare/v3.1.2...v3.1.3) - 2026-05-17

### Other

- *(docs)* pin Documentation workflow to macos-26
- widen apple-metal to <0.9 (use v0.8.0 with @available guards)

## [3.1.2](https://github.com/doom-fish/screencapturekit-rs/compare/v3.1.1...v3.1.2) - 2026-05-17

### Fixed

- *(docs)* backtick ScreenCaptureKit in README to satisfy doc-markdown
- *(docs)* drop non-existent com.apple.security.screen-capture entitlement ([#144](https://github.com/doom-fish/screencapturekit-rs/pull/144))
- *(stream-config)* pin BGRA as default pixel format ([#145](https://github.com/doom-fish/screencapturekit-rs/pull/145))

### Other

- *(deps)* publish-friendly Cargo.toml; move sibling paths to local .cargo/config
- add explicit CodeQL workflow on macos-26 (Rust-only)
- pin apple-metal-rs sibling to v0.7.1 + restrict matrix to macos-26
- drop macos-14 from build + leak-check matrix
- *(siblings)* pin apple-cf/apple-metal sibling clones to v0.6.x
- *(lint)* run on macos-26 so --all-features can compile macos_26_0 code
- *(workflow)* clone sibling path-dependency repos before build
- widen apple-cf / apple-metal version constraints
- fmt + audit-v2 follow-ups

## [3.1.1](https://github.com/doom-fish/screencapturekit-rs/compare/v3.1.0...v3.1.1) - 2026-05-16

### Fixed

- *(error)* correct `SC_STREAM_ERROR_DOMAIN` to match Apple's exported `SCStreamErrorDomain` constant

## [3.1.0](https://github.com/doom-fish/screencapturekit-rs/compare/v3.0.1...v3.1.0) - 2026-05-16

### Added

- *(coverage)* add `COVERAGE.md` and certify the audited `ScreenCaptureKit` surface
- *(picker)* add `SCContentSharingPickerConfiguration::allowed_picker_modes()`
- *(recording)* add `SCRecordingOutputConfiguration::output_url()`
- *(config)* add `SCStreamConfiguration::color_space_name()` and RGBA background-color accessors

### Fixed

- *(preset)* map `CaptureHDRRecordingPreservedSDRHDR10` to Apple's macOS 26 HDR-recording preset
- *(config)* retain assigned `CGColorRef` / `CFStringRef` values for `backgroundColor`, `colorSpaceName`, and `colorMatrix`
- *(config)* round-trip `SCStreamConfiguration` color and preset properties in tests
- *(deps)* align local `apple-cf` / `apple-metal` version bounds with 0.6
- *(examples)* import `IOSurfaceMetalExt` where `apple-metal` 0.6 requires the trait in scope

## [2.1.0](https://github.com/doom-fish/screencapturekit-rs/compare/v2.0.0...v2.1.0) - 2026-05-11

### Added

- *(screenshot)* add rgba_data_into / bgra_data_into for buffer reuse

### Fixed

- *(test)* make data_into test robust to non-deterministic capture content
- *(docs)* wrap README batched-API code samples for doctest
- *(lint)* add backticks + Eq derives to satisfy clippy -D warnings
- *(examples)* 03_audio_capture only registered Screen handler

### Other

- *(ffi-string)* stack-allocate the buffer for small strings
- migrate 02_window_capture + 14_app_capture to snapshot(); document batched APIs in README
- *(examples)* migrate 07_list_content to snapshot() + add 24 showcase
- *(perf)* add live capture profiling driver + symbolicate scripts
- *(screenshot)* add native-BGRA fast path skipping channel swap
- *(bench)* add audio+video throughput + audio_buffer_list micro-bench
- batched FFI + zero-init removal across hot paths

## [2.0.0](https://github.com/doom-fish/screencapturekit-rs/compare/v1.5.4...v2.0.0) - 2026-05-06

### Added

- *(picker)* expose SCContentSharingPicker.isActive getter and setter
- *(picker)* expose SCContentSharingPicker.defaultConfiguration
- *(cm)* expose SCStreamFrameInfo.presenterOverlayContentRect attachment
- *(pixel-format)* [**breaking**] surface unrecognised codes via PixelFormat::Unknown
- *(error)* [**breaking**] mark SCStreamErrorCode as #[non_exhaustive]

### Fixed

- *(ci)* use release-plz prebuilt action instead of cargo install
- *(build)* force `--sdk macosx` in xcrun invocation to bypass stale CLT defaults
- *(pixel-format)* [**breaking**] normalise PartialEq/Hash through FourCharCode
- *(panic-safety)* wrap user code in remaining extern "C" callbacks
- *(build)* [**breaking**] propagate every macos_* feature; fail loudly on SDK detection failure
- *(build)* improve rebuild triggers and xcode-select error visibility
- *(ffi)* defend FFI string helpers against malformed Swift output
- *(stream)* [**breaking**] require Send + Sync on output and delegate traits
- *(completion)* atomic guard against double-invocation; lost-wakeup race in poll
- *(async)* lost-wakeup race in NextSample/NextRecordingEvent polls; clippy
- *(swift)* correct C-header drift; document dispatch-queue affinity deviation
- *(stream)* panic-safety, lock contention, and hot-path allocation in sample dispatch

### Other

- *(deps)* upgrade dev-dependencies to current major versions
- *(swift-bridge)* re-enable SwiftLint force_unwrapping rule
- *(examples)* add Tauri entitlements + warn 23_client_server is toy IPC
- *(examples)* replace permission-sensitive panics with graceful skip messages
- *(api)* clarify hot-path costs, lifetime conventions, and prelude omissions
- route permission-skip messages to stderr with SKIP: prefix (M12)
- cover YUV pixel format and mid-capture handler lifecycle (M11)
- *(bench)* rewrite frame-throughput bench; add stream-startup bench
- end-to-end cross-stream isolation regression test for #135

## [1.5.4](https://github.com/doom-fish/screencapturekit-rs/compare/v1.5.3...v1.5.4) - 2026-03-09

### Fixed

- per-stream callback routing to prevent cross-stream sample leaking ([#135](https://github.com/doom-fish/screencapturekit-rs/pull/135)) ([#136](https://github.com/doom-fish/screencapturekit-rs/pull/136))

## [1.5.3](https://github.com/doom-fish/screencapturekit-rs/compare/v1.5.2...v1.5.3) - 2026-03-05

### Fixed

- skip native build on docs.rs to fix badge

### Other

- extract link_swift_bridge to fix clippy too-many-lines

## [1.5.2](https://github.com/doom-fish/screencapturekit-rs/compare/v1.5.1...v1.5.2) - 2026-03-05

### Fixed

- use pointer::cast for clippy ptr_as_ptr lint
- use system allocator for Swift-allocated AudioBufferList deallocation ([#129](https://github.com/doom-fish/screencapturekit-rs/pull/129))
- use system allocator for Swift-allocated AudioBufferList deallocation ([#132](https://github.com/doom-fish/screencapturekit-rs/pull/132))
- cross-arch swift build and CI symbol check reliability ([#131](https://github.com/doom-fish/screencapturekit-rs/pull/131))

### Other

- add allocator mismatch regression test for AudioBufferList
- Revert "fix: use system allocator for Swift-allocated AudioBufferList deallocation ([#132](https://github.com/doom-fish/screencapturekit-rs/pull/132))"

## [1.5.1](https://github.com/doom-fish/screencapturekit-rs/compare/v1.5.0...v1.5.1) - 2026-02-25

### Fixed

- use cargo features instead of macOS SDK version ([#126](https://github.com/doom-fish/screencapturekit-rs/pull/126))

### Other

- *(deps)* update eframe requirement from 0.30 to 0.33 ([#121](https://github.com/doom-fish/screencapturekit-rs/pull/121))

## [1.5.0](https://github.com/doom-fish/screencapturekit-rs/compare/v1.4.2...v1.5.0) - 2025-12-20

### Added

- add WebRTC screen streaming example
- *(examples)* add full wgpu screen capture viewer
- *(examples)* add full egui viewer with eframe

### Fixed

- remove tauri build artifacts from git tracking
- *(examples)* simplify tauri example shader and config
- *(tests)* remove unnecessary unsafe block
- *(lint)* resolve clippy warnings and update API naming
- *(lint)* resolve clippy doc_markdown warnings
- *(examples)* correct wgpu row stride and sRGB color

### Other

- update .gitignore for tauri example build artifacts
- remove RwLock+Sync changes, keep Mutex for handler registry
- fix README code block rendering on GitHub
- fix README code block rendering on GitHub
- fix clippy doc_markdown warning for IOSurface
- rename SCContentFilter::with() to create() and add audio enums
- update SCContentFilter API calls and benchmark label
- fix failing doctests
- enhance Cargo.toml with lints, badges, and example features
- update README with examples 18-23 and fix module structure
- *(examples)* remove unused list_applications from tauri example
- *(examples)* remove unused RecordingState from tauri example
- *(examples)* update tauri README to match current code
- format tauri example code
- add crates.io badges and egui/bevy examples
- add Used By section, FUNDING.yml, and integration examples
- *(deps)* update criterion requirement from 0.5 to 0.8 ([#117](https://github.com/doom-fish/screencapturekit-rs/pull/117))

## [1.4.2](https://github.com/doom-fish/screencapturekit-rs/compare/v1.4.1...v1.4.2) - 2025-12-15

### Fixed

- remove whitespace between badges

### Other

- change example sample rate that isn't 48000 to be 24000 (which is actually valid) ([#116](https://github.com/doom-fish/screencapturekit-rs/pull/116))
- update README badges to match LazyVim style

## [1.4.1](https://github.com/doom-fish/screencapturekit-rs/compare/v1.4.0...v1.4.1) - 2025-12-11

### Fixed

- correct include_applications doctest to pass required second argument

### Other

- improve lib.rs documentation with more examples and patterns
- simplify window title comparison in example
- add missing examples 16 and 17 to lib.rs

## [1.4.0](https://github.com/doom-fish/screencapturekit-rs/compare/v1.3.0...v1.4.0) - 2025-12-11

### Added

- *(iosurface)* add plane access methods to lock guard
- add IOSurface::create_with_properties for multi-planar surfaces
- *(examples)* improve metal app VU meter and add texture example
- *(cm)* add comprehensive CMBlockBuffer API with cursor support
- *(example)* demonstrate IOSurface introspection APIs
- expand IOSurface API and add async improvements
- *(metal)* add vertex descriptor and UI helpers
- *(cm)* add Debug and Clone impls for CoreMedia types
- *(recording,screenshot)* add Debug impls
- *(stream)* add delegate registry with reference counting
- *(async)* add Debug impls for async types
- add Metal/IOSurface helpers and audio format improvements
- *(screenshot)* add multi-format image saving support
- *(cm)* add frame info accessors to CMSampleBuffer

### Fixed

- *(tests)* update import after completion rename
- *(docs)* use ignore for async feature-gated doctest
- *(error)* correct SCStreamErrorCode values to match Apple SDK
- *(recording)* use ref-counted delegate registry for SCRecordingOutput
- *(example)* add window fallback and CG init to 02_window_capture
- *(example)* handle NaN in waveform vertex calculation
- *(example)* handle NaN in waveform peak calculation
- *(stream)* clone handlers when cloning SCStream
- *(stream)* increment delegate ref count on clone
- *(filter)* remove Default impl and panic on empty builder

### Other

- remove demo.mp4 from git tracking (now hosted externally)
- Update README.md
- Add GitHub asset link to README
- Update README.md
- update
- update video
- move demo video before TOC
- add 15s high quality demo video
- use GIF for README demo (GitHub compatibility)
- add demo video to README
- improve module documentation with examples and tables
- reorganize pixel buffer and IOSurface modules
- add tokio async/await tests for FFI callbacks
- add content sharing picker tests
- add async future polling and version-specific tests
- add async stream capture tests
- add async stream lifecycle tests
- add Metal vertex descriptor and render encoder tests
- expand async stream tests
- add Metal layer, render pass, buffer, and closure API tests
- add comprehensive Metal device and texture tests
- expand async API and metal tests
- add IOSurface creation API and comprehensive tests
- add comprehensive tests for CMBlockBuffer, pixel buffer, and async API
- cancel in-progress runs on new push to same branch
- *(tests)* extract inline tests from metal.rs to tests/
- remove macos-14-intel from CI matrix
- *(cm)* remove unused SCStreamFrameInfoKey
- *(utils)* rename sync_completion to completion
- *(cg)* split into separate modules
- use macos-14-intel instead of macos-14-large
- add cargo fmt to testing instructions
- apply cargo fmt formatting
- use macos-15-intel label, remove macos-26 Intel (not available)
- update matrix to include Intel/ARM for macOS 14+
- *(deps)* update winit to 0.30 and raw-window-handle to 0.6
- fix formatting issues
- *(examples)* improve full_metal_app example
- *(swift)* minor formatting cleanup
- remove unused dependency
- *(async_api)* convert doc examples from ignore to no_run
- *(content_sharing_picker)* convert doc examples from ignore to no_run
- *(metal)* convert doc examples from ignore to no_run
- *(screenshot_manager)* convert doc examples from ignore to no_run
- *(configuration)* convert doc examples from ignore to no_run
- *(sync_completion)* convert doc example from ignore to no_run
- update README to use macos_26_0 as latest feature
- fix rustfmt formatting issues
- *(tests)* rename sync_completion_tests to completion_tests

## [1.3.0](https://github.com/doom-fish/screencapturekit-rs/compare/v1.2.0...v1.3.0) - 2025-11-30

### Added

- *(examples)* enhance memory leak test with comprehensive API coverage
- *(ffi)* add optimized batch retrieval and owned strings
- *(examples)* add missing API coverage examples
- *(example)* refactor metal_overlay with recording/screenshot modules
- *(ffi)* add FFI bindings for new APIs
- *(picker)* add presentation mode and single window style
- *(cm)* add CMTime operations and frame status predicates
- *(stream)* add sync clock and filter stream type
- *(config)* add capture resolution type support (macOS 14.0+)
- *(filter)* add excluding applications filter variant
- *(screenshot)* add SCScreenshotConfiguration content type support
- *(async)* add async screenshot APIs for macOS 15.2/26.0
- *(stream)* add closure-based delegate builders
- *(example)* add recording menu option (macOS 15.0+)
- *(example)* use macOS 26 screenshot API when available
- *(cg)* add CGImage::save_png() with auto-open
- *(example)* add screenshot option to metal_overlay
- *(example)* enable mic-only capture without video source
- *(example)* enhance metal_overlay with synthwave UI
- *(stream)* expose as_ptr for internal use
- *(picker)* add show_for_stream methods
- *(audio)* add audio buffer list access
- *(picker)* add SCPickedSource to identify selected content type
- *(audio)* add audio input device enumeration API
- *(examples)* use SCContentSharingPicker for content selection
- *(examples)* preserve aspect ratio and center UI panels
- *(examples)* add real audio waveform and vertical gain meters
- *(shareable_content)* add missing SDK methods
- *(screenshot)* add HDR screenshot example and tests
- *(screenshot)* add macOS 26.0 advanced screenshot APIs
- *(async)* add async picker example and tests
- *(async)* add AsyncSCContentSharingPicker for non-blocking picker UI
- *(recording)* add full video codec and file type arrays
- *(config)* add CaptureHDRRecordingPreservedSDRHDR10 preset
- *(delegate)* add stream active/inactive callbacks (macOS 15.2+)
- *(examples)* add metal_overlay example with GPU rendering
- *(examples)* integrate new macOS 14.0-15.2 features into examples
- *(picker)* add SCContentSharingPicker enhancements for macOS 14.0+
- *(recording)* add SCRecordingOutput features for macOS 15.0+
- *(screenshot)* add capture_image_in_rect for macOS 15.2+
- *(content)* add SCShareableContentInfo for macOS 14.0+
- *(filter)* add SCContentFilter properties for macOS 14.0-15.2
- *(config)* add new SCStreamConfiguration options for macOS 14.0-15.0
- *(error)* add new error types for macOS 14.0+ stream events
- *(config)* add builder pattern with ::new() and with_* methods

### Fixed

- improve leak count parsing for 'Process N: X leaks' format
- *(async)* fix memory leak in AsyncCompletion and add leak check to CI
- *(recording)* wait for recording_did_finish before opening file
- add macos_13_0 feature gate to synchronization_clock in example
- add macos_14_0 feature gate to captures_shadows_only tests
- add feature gates to example for content_rect, point_pixel_scale, and Microphone
- use rawValue comparison for SCStreamOutputType to fix SDK compatibility
- add SCREENCAPTUREKIT_HAS_MACOS26_SDK guard for macOS 26+ APIs
- add macOS version availability guards for Swift APIs
- guard recording output FFI with compiler version check for macOS 13
- remove non-existent with_average_bitrate method calls
- resolve clippy warnings
- remove non-existent average_bitrate API
- *(swift)* implement stub configuration properties
- *(swift)* implement stub configuration properties
- remove dead code and fix test errors
- *(memory)* add leak fixes and comprehensive memory tests
- *(audio)* correct AudioStreamBasicDescription repr
- *(picker)* activate app and cleanup observer before showing
- *(examples)* use SCShareableContent instead of blocking picker
- *(examples)* update recording_output example to use builder pattern
- *(picker)* remove tokio-dependent async methods

### Other

- ignore Apple framework leaks, fail only on our code leaks
- fail leak check on any leaks including Apple framework leaks
- run leak-check on all platforms in matrix
- run leak-check parallel to build, gate releases, move docs to release trigger
- fix formatting in leak check example
- Remove non-existent SCStreamConfiguration APIs
- add 16_full_metal_app to examples list
- fix content picker API examples in README
- rename 16_metal_overlay to 16_full_metal_app
- rename metal_overlay example to 16_metal_overlay
- update lib.rs feature flags and examples list
- update README to match current API
- add macOS 26 (Tahoe) to build matrix
- fix formatting in memory leak check example
- improve doc comments for audio and block buffer modules
- update documentation to reflect current API
- update references to renamed memory leak example
- *(test)* convert leak test to example for better isolation
- add note about running memory tests single-threaded
- fix clippy warnings and format code
- *(swift)* use public APIs for filter content extraction
- *(examples)* update README with new examples
- *(examples)* extract input handling to separate module
- improve code quality and fix memory leaks
- add copilot instructions and Apple docs download script
- *(error)* replace specific error variants with SCStreamErrorCode
- *(example)* split metal_overlay into modules
- *(example)* remove unused metal_overlay module files
- *(config)* remove get_ prefix from getters
- *(example)* modularize metal_overlay example
- improve metal overlay UX and mic device API
- *(example)* improve metal_overlay UX with menu navigation
- *(picker)* rename async pick() to show() for consistency
- *(picker)* replace blocking API with callback-based API
- add coverage for missing SDK features
- *(api)* remove get_ prefix from non-configuration getters
- fix clippy warnings in docs and tests
- *(cm)* standardize CM/CV type method naming
- *(api)* remove deprecated APIs and standardize naming
- *(api)* standardize Rust API patterns and naming
- *(swift-bridge)* standardize API patterns and error handling
- add version-specific feature testing per macOS runner
- update README with new APIs and feature flags
- *(picker)* add async API documentation and improve examples
- update README and Cargo.toml for new features
- fix clippy doc_markdown warnings and update examples
- update documentation to use builder pattern API
- fix build badge workflow filename
- use major version only in README examples

### Added

- **Memory Leak Example** - `15_memory_leak_check.rs` for comprehensive memory leak testing with `leaks`
- **New Examples** - `12_stream_updates.rs`, `13_advanced_config.rs`, `14_app_capture.rs`
- **Batch FFI Retrieval** - Optimized batch retrieval functions for displays, windows, and applications
- **Comprehensive Memory Tests** - Tests covering audio, microphone, filters, and all content types

### Changed

- **Input Module** - Extracted input handling from metal_overlay to reusable module
- **Swift FFI Boundary** - Moved parsing/validation logic to Swift side for cleaner Rust code
- **Owned Strings** - Changed FFI string functions to return owned strings where appropriate

### Fixed

- Memory leak fixes in stream lifecycle and content filter creation
- Removed dead code and stub implementations
- Fixed clippy warnings across codebase
- Corrected non-existent API method calls

## [1.2.0](https://github.com/doom-fish/screencapturekit-rs/compare/v1.1.0...v1.2.0) - 2025-11-28

### Added

- implement synchronous error propagation for stream operations
- add AsyncSCScreenshotManager for async screenshot capture

### Fixed

- add macOS 14.0 availability check for updateConfiguration
- *(ffi)* add backticks to doc comments for clippy
- *(tests)* initialize CoreGraphics for headless CI environments
- resolve clippy warnings with --all-features
- add semicolon to satisfy clippy lint
- resolve all clippy warnings
- use correct FFI function for async shareable content

### Other

- separate lint job from per-platform build matrix
- fix formatting issues
- replace builder pattern with mutable configuration
- update content_sharing_picker to use SyncCompletion
- unify async completion patterns with AsyncCompletion<T>
- unify sync completion patterns across codebase
- fix formatting issues
- consolidate workflows into single CI pipeline
- replace mpsc channel with Mutex+Condvar in content sharing picker
- replace mpsc channel with Mutex+Condvar in screenshot manager
- update version to 1.1 in README

## [1.1.0] - 2025-11-28

### Changed

- **BREAKING**: `SCContentFilter::build()` renamed to `builder()` for consistency
- **BREAKING**: Config setters now return `Self` directly instead of `&mut Self` for cleaner builder pattern

### Fixed

- Documentation fixes for builder pattern API

## [1.0.0] - 2025-11-27

### Added

- **New Builder API** - `SCStreamConfiguration::builder()` with fluent chainable methods
- **Async API** - Runtime-agnostic async support with `AsyncSCStream` and `AsyncSCShareableContent`
- **Closure Handlers** - Support for closure-based output handlers in addition to trait implementations
- **Recording Output** - Direct video file recording with `SCRecordingOutput` (macOS 15.0+)
- **Content Sharing Picker** - System UI for content selection with `SCContentSharingPicker` (macOS 14.0+)
- **Screenshot Manager** - Single-frame capture with `SCScreenshotManager` (macOS 14.0+)
- **IOSurface Access** - Zero-copy GPU texture access for Metal/OpenGL integration
- **Custom Dispatch Queues** - Control callback threading with QoS levels
- **HDR Capture** - `SCCaptureDynamicRange` for HDR/SDR modes (macOS 15.0+)
- **Microphone Capture** - Audio input capture support (macOS 15.0+)
- **Feature Flags** - Granular macOS version feature gates (`macos_13_0` through `macos_15_0`)

### Changed

- **BREAKING**: `SCStreamConfiguration::build()` is now deprecated, use `builder()` instead
- Improved memory management with proper reference counting
- Swift bridge build output now goes to `OUT_DIR` for clean `cargo publish`
- Comprehensive documentation and examples

### Fixed

- Memory leaks in stream lifecycle
- Double-free issues in SCStream
- Thread safety improvements

## [0.3.6](https://github.com/doom-fish/screencapturekit-rs/compare/v0.3.5...v0.3.6) - 2025-08-04

### Added

- Get and set sample rate via SCStreamConfiguration ([#94](https://github.com/doom-fish/screencapturekit-rs/pull/94))

### Other

- *(deps)* update core-graphics requirement from 0.24 to 0.25 ([#92](https://github.com/doom-fish/screencapturekit-rs/pull/92))
- workflows
- Update CHANGELOG.md
- Delete .github/workflows/contrib.yml

## [0.3.5](https://github.com/doom-fish/screencapturekit-rs/compare/v0.3.4...v0.3.5) - 2025-02-06

### Other

- fix releaze action
- fix bad cargo.toml

## [0.3.4](https://github.com/doom-fish/screencapturekit-rs/compare/v0.3.3...v0.3.4) - 2025-01-29

### Other

- chore(contributors) update contrib ([#80](https://github.com/doom-fish/screencapturekit-rs/pull/80))

## [0.3.3](https://github.com/doom-fish/screencapturekit-rs/compare/v0.3.2...v0.3.3) - 2025-01-29

### Added

- add showsCursor configuration option (#72)

### Other

- Fix scstream double free ([#74](https://github.com/doom-fish/screencapturekit-rs/pull/74))
- *(deps)* update block2 requirement from 0.5 to 0.6 (#75)

## [0.3.2](https://github.com/doom-fish/screencapturekit-rs/compare/v0.3.1...v0.3.2) - 2024-12-19

### Added

- add Send trait for SCShareableContent (#59)
- add screenshot manager capture (#58)
- add configuration options for captured frames (#57)

## [0.3.1](https://github.com/doom-fish/screencapturekit-rs/compare/v0.3.0...v0.3.1) - 2024-11-29

### Other

- remove old changelog
