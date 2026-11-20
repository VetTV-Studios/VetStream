# VetStream (working title)

A stripped, guided streaming app built on OBS Studio's engine —
Twitch Studio simplicity without the OBS bloat. By VetTV-Studios.

## Plan

- **v1 (this phase):** stripped OBS 33.0.1 build (no browser source/CEF,
  VLC, AJA, DeckLink, virtual camera, VST, WebRTC, SRT/RIST, NVIDIA
  effects SDKs) launched from a small Rust/Tauri companion that does
  first-run setup (mic/camera/game pickers, encoder defaults), scene
  templates (Starting Soon, Game + Webcam, Just Chatting, BRB,
  Ending), and one-click Go Live to X / Rumble / Twitch / custom RTMP.
  The companion drives OBS over obs-websocket and generates OBS
  profile/scene-collection JSON in our own schema.
- **v2.0:** replace the OBS Qt interface with our own simple UI
  directly on libobs, reusing the v1 wizard, templates, destinations,
  and settings schema. v1 setups must import into v2.0 unchanged.

## Building the stripped OBS (v1 engine)

Prerequisites: VS2022 BuildTools with MSVC **and the ATL component**
(`Microsoft.VisualStudio.Component.VC.ATL` — obs-qsv11, win-dshow and
captions need `atlbase.h`), Windows 10/11 SDK, CMake 3.30+.

1. Fork: https://github.com/VetTV-Studios/obs-studio (upstream:
   obsproject/obs-studio), pinned to tag **33.0.1**.
2. Copy `CMakeUserPresets.vetstream.json` from this repo into the
   obs-studio checkout as `CMakeUserPresets.json` (git-ignored upstream).
3. Run `.\build-vetstream.ps1` from this repo (configure + build).

The preset retargets OBS 33's `windows-x64` preset from VS2026 to
VS2022 and applies the strip list. Anything not listed stays at OBS
defaults — notably NVENC, QSV, RNNoise/Speex noise suppression,
game/window/display capture, WASAPI, and obs-websocket stay **on**.

## License

VetStream's engine is OBS Studio (GPLv2); every binary release must
ship with its corresponding source. VetStream is not affiliated with
the OBS Project or Twitch.
