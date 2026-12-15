<div align="center">

<img src="public/icon.png" width="96" alt="Notlok icon" />

# Notlok

**Voice notes, written down on your own computer.**

Record a meeting or a lecture, read the transcript while it is still running,<br />
and turn it into a summary with the AI model you choose.

[![Build](https://github.com/unkownpr/Notlok/actions/workflows/build.yml/badge.svg)](https://github.com/unkownpr/Notlok/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/unkownpr/Notlok)](https://github.com/unkownpr/Notlok/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)

**English** · [Türkçe](README.tr.md)

</div>

<p align="center">
  <img src="docs/record-en.jpg" width="49%" alt="Recording with the live transcript" />
  <img src="docs/history-en.jpg" width="49%" alt="A saved recording with its AI report" />
</p>

## Why Notlok

- **Your audio stays with you.** Speech is recognised by [Whisper](https://github.com/ggerganov/whisper.cpp) on your machine. No account, no cloud, no upload.
- **Both sides of a call.** The microphone and the system audio are recorded together, in order.
- **Text while you talk.** The transcript grows about every 20 seconds, during the recording.
- **Reports on your terms.** Summaries come from any OpenAI-compatible server: OpenRouter, Google Gemini, or a local Ollama or LM Studio that never leaves your computer.
- **Nothing gets lost.** A recording is saved after every transcribed part.
- **Free and open source.** MIT licensed. Turkish and English interface, light and dark theme.

## Install

Download the installer from the [latest release](https://github.com/unkownpr/Notlok/releases/latest).

| System | File |
| --- | --- |
| macOS 13 or newer, Apple Silicon | `.dmg` |
| Windows 10 / 11, 64-bit | `.msi` or `.exe` |

The macOS build is not notarized by Apple. If macOS says the app is damaged, run this once:

```sh
xattr -cr /Applications/Notlok.app
```

## How it works

1. **Pick a model.** On first start Notlok offers to download a speech recognition model.
2. **Press record.** The text appears while you speak. On macOS, system audio needs the Screen Recording permission.
3. **Create a report** (optional). Choose a server and a model in Settings, then press *Create report* on any recording.

## Models

| Model | Download | |
| --- | --- | --- |
| Tiny | 77 MB | A quick try on a slow computer. |
| Base | 147 MB | |
| Small | 487 MB | |
| Large v3 Turbo (quantized) | 574 MB | **Recommended.** The turbo model at a third of its size. |
| Medium | 1.5 GB | |
| Large v3 Turbo | 1.6 GB | |
| Large v3 | 3.1 GB | The most accurate, and the slowest. |

Models come from [ggerganov/whisper.cpp on Hugging Face](https://huggingface.co/ggerganov/whisper.cpp) and are kept in the app's data folder.

## AI reports

| Server | Address | API key |
| --- | --- | --- |
| OpenRouter | `https://openrouter.ai/api/v1` | required |
| Google Gemini | `https://generativelanguage.googleapis.com/v1beta/openai` | required |
| Ollama (local) | `http://localhost:11434/v1` | not needed |
| LM Studio (local) | `http://localhost:1234/v1` | not needed |

Any other server that speaks the OpenAI chat completions API can be typed in.

## Privacy

| | Where it goes |
| --- | --- |
| Audio | Nowhere. It is transcribed in memory and never written to disk. |
| Transcripts and reports | A file in the app's data folder on your computer. |
| API keys | The system keychain (macOS Keychain, Windows Credential Manager). |
| A transcript you ask a report for | The server you chose, over https. Plain `http` is accepted only for a server on the same computer. |

Besides that, Notlok downloads the models you pick from Hugging Face, asks the AI server you set up for its model list, and asks GitHub whether a newer version exists.

## Development

You need Node.js 22 and stable Rust. On macOS also the Xcode command line tools; on Windows the MSVC build tools, CMake and LLVM.

```sh
npm ci
npm run tauri dev      # run the app
npm run tauri build    # build the installer
```

### Checks

```sh
make qa                 # everything in Docker, nothing installed on your machine
make qa RUST= NODE=     # the same with your local Rust and Node
```

`make qa` runs the formatters, Clippy, the type check, Biome and all tests, then builds the interface. `make olc` is the quick half of it, without the tests.

### Layout

```
src/                  interface (React + TypeScript)
tests/                interface tests (Vitest)
src-tauri/core/       logic without hardware: audio mixing, history, AI requests, model list
src-tauri/core/tests/ its tests
src-tauri/src/        the Tauri app: commands, audio capture, macOS bridge
src-tauri/swift/      system audio capture on macOS (ScreenCaptureKit)
```

The `core` crate depends on neither audio devices nor Tauri, so its tests run anywhere. The app crate around it compiles only on a system with the right audio stack; GitHub Actions builds it on macOS and Windows for every pull request.

### Releasing

```sh
./prepare-release.sh 3.0.1
git push origin main --tags
```

GitHub Actions builds the installers and attaches them to a draft release. `notarize.sh` notarizes a macOS `.dmg` if you have an Apple developer account.

## Contributing

Issues and pull requests are welcome. Run `make qa` before you open one.

## License

[MIT](LICENSE)
