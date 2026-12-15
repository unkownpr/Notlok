# Changelog

All notable changes to Notlok will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [3.0.0] - Unreleased

Notlok is now fully free and open source. The backend and the interface were rewritten.

### Added
- Live transcription: text arrives about every 20 seconds while recording.
- Microphone and system audio are mixed on one timeline, so both sides of a call are transcribed in order.
- Models: Large v3 Turbo, its quantized variant (recommended, 574 MB) and Large v3.
- AI reports through any OpenAI-compatible server, including local Ollama and LM Studio.
- Automatic language detection.
- Recordings and API keys from 2.x are taken over on first start.

### Changed
- API keys moved from the webview's storage to the system keychain.
- History moved to a file in the app's data folder and is saved after every transcribed part.
- Update check reads GitHub Releases.
- One screen each for recording, history and settings.

### Fixed
- Recordings were always transcribed as Turkish, whatever language was chosen.
- System audio on macOS was silently cut after 10 minutes.
- The chosen microphone was ignored.
- A model download that was cut short was treated as complete.

### Removed
- License keys, the 60-second limit and every premium check.
- Parakeet models.

## [2.0.6] - 2025-01-26

### Fixed
- 🔧 Fixed macOS DMG "damaged" error by enabling code signing
- ✅ Added `signingIdentity: "-"` for ad-hoc signing
- ✅ Enabled `hardenedRuntime: true` for better security

### Added
- 📝 Added comprehensive macOS build guide (`BUILD_MACOS.md`)
- 🔐 Added notarization script (`notarize.sh`)
- 📚 Added Flowglad integration guide (`FLOWGLAD_INTEGRATION_GUIDE.md`)

### Changed
- 🔨 Updated Tauri config for proper macOS code signing

## [2.0.5] - 2025-01-25

### Previous Release
- Full AI-powered transcription
- LemonSqueezy license integration
- Freemium model (60s recording limit for free users)
- Premium features: unlimited recording, AI reports, history
- Multi-language support (Turkish & English)
- Whisper & Parakeet model support

---

## Version Format

`MAJOR.MINOR.PATCH`

- **MAJOR**: Breaking changes
- **MINOR**: New features (backwards compatible)
- **PATCH**: Bug fixes

## Links

- [GitHub Releases](https://github.com/unkownpr/Notlok/releases)
