# DroidLoader

An experimental Android-hosted tool for connecting to and managing a personally owned iPhone.

## Current milestone: 0.1.0

- [x] Separate Tauri + React + Rust app scaffold
- [x] Initial device-connection screen
- [ ] Build an APK with GitHub Actions
- [ ] Add Android USB Host API integration and request USB permission
- [ ] Identify an attached iPhone from its USB descriptors
- [ ] Verify device communication on real Android + iPhone hardware

**Important:** USB enumeration is not the same as iPhone communication. This first build is only the app shell and Rust bridge. Pairing, device protocols, signing, and installation are later milestones.

## Architecture

- UI: React + TypeScript
- Application shell: Tauri 2
- Core: Rust
- Android hardware access: native Android plugin using Android USB Host API
- Builds: GitHub Actions

The existing iLoader source in this repository is a protocol and implementation reference. The Android app is isolated in this directory so desktop iLoader files are not changed by the prototype.