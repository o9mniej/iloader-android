# DroidLoader

An experimental Android-hosted tool for connecting to and managing a personally owned iPhone.

## Current milestone: 0.2.0

- [x] Separate Tauri + React + Rust app scaffold
- [x] Initial device-connection screen
- [x] Build an APK with GitHub Actions
- [x] Integrate Android USB Host API device enumeration
- [ ] Request Android USB permission for a selected device
- [ ] Identify an attached iPhone from its USB descriptors
- [ ] Verify device communication on real Android + iPhone hardware

**Important:** This milestone enumerates USB devices and reads their descriptors. It does not request USB access permission, communicate with an iPhone, pair with it, or install apps. Those are separate milestones.

## Architecture

- UI: React + TypeScript
- Application shell: Tauri 2
- Core: Rust
- Android hardware access: native Kotlin Tauri plugin using Android USB Host API
- Builds: GitHub Actions

The existing iLoader source in this repository is a protocol and implementation reference. The Android app is isolated in this directory so desktop iLoader files are not changed by the prototype.
