# Prototype test matrix

This matrix defines what must be checked before the initial WebKitGTK candidate is accepted. A test is not passed merely because the application compiles.

| Area | Test | Expected result |
|---|---|---|
| Startup | Launch on Debian 13 / KDE / Wayland | Window opens without crash |
| Navigation | Load HTTP and HTTPS pages | Page loads; certificate errors remain visible |
| Redirects | Follow ordinary redirects | Final destination loads |
| JavaScript | Exercise a modern JS-heavy site | Core interactions work |
| Authentication | Sign in to a test account on a supported site | Login and session flow complete |
| Media | Play HTML5 audio and video | Playback and controls work |
| Downloads | Download a normal file | User can save it to a chosen location |
| Uploads | Upload a test file | File chooser and upload work |
| Web APIs | Test WebAssembly and WebGL examples | Required APIs work or limitations are documented |
| Permissions | Request camera/microphone on a test page | Permission is not silently granted |
| Stability | Browse several sites for an extended session | No repeatable crash or runaway resource use |
| Recovery | Trigger a renderer/page failure where possible | Browser remains recoverable |
| Privacy | Inspect browser-owned network activity | No undocumented browser telemetry or tracking |

## Test record

For every test run, record:

- Date and Debian package versions.
- Rust compiler and crate versions.
- WebKitGTK runtime version.
- Desktop session (Wayland or X11).
- Hardware and graphics driver.
- Test URL and exact steps.
- Result, logs, and known limitations.

## Status

All runtime checks are **not yet tested**. The GitHub Actions workflow can check formatting, compilation, and Clippy in a Debian Trixie container; it cannot replace a real desktop session or website compatibility testing.
