# Notlok

Notlok records a meeting or a lecture and writes down what was said, on your own computer.
It can also turn the transcript into a summary with an AI model of your choice.

- **Local transcription.** Speech is recognised by [Whisper](https://github.com/ggerganov/whisper.cpp) on your machine. The audio never leaves it.
- **Both sides of a call.** The microphone and the system audio are recorded together.
- **Live text.** The transcript grows while you record, about every 20 seconds.
- **AI reports, optional.** Any OpenAI-compatible server works: OpenRouter, Google Gemini, or a local Ollama or LM Studio. Only the transcript is sent, only when you ask for a report, and only to the server you chose.
- **History.** Every recording is saved after each transcribed part, so a crash loses at most the last few seconds.
- Turkish and English interface, light and dark theme. Free and open source, no account.

## Install

Download the installer from the [releases page](https://github.com/unkownpr/Notlok/releases/latest).

| System | File | Notes |
| --- | --- | --- |
| macOS 13 or newer, Apple Silicon | `.dmg` | System audio needs the Screen Recording permission. |
| Windows 10 / 11, 64-bit | `.msi` or `.exe` | |

The macOS build is not notarized by Apple. If macOS says the app is damaged, run this once:

```sh
xattr -cr /Applications/Notlok.app
```

On first start Notlok offers to download a speech recognition model.

## Models

| Model | Download | Use it when |
| --- | --- | --- |
| Tiny | 77 MB | You want a quick try on a slow computer. |
| Base | 147 MB | |
| Small | 487 MB | |
| Large v3 Turbo (quantized) | 574 MB | **Recommended.** The turbo model at a third of its size. |
| Medium | 1.5 GB | |
| Large v3 Turbo | 1.6 GB | |
| Large v3 | 3.1 GB | You need the best accuracy and have the memory for it. |

Models come from [ggerganov/whisper.cpp on Hugging Face](https://huggingface.co/ggerganov/whisper.cpp) and are stored in the app's data folder.

## AI reports

Open Settings, choose a server, and pick a model.

| Server | Address | API key |
| --- | --- | --- |
| OpenRouter | `https://openrouter.ai/api/v1` | required |
| Google Gemini | `https://generativelanguage.googleapis.com/v1beta/openai` | required |
| Ollama (local) | `http://localhost:11434/v1` | not needed |
| LM Studio (local) | `http://localhost:1234/v1` | not needed |

Any other server that speaks the OpenAI chat completions API can be typed in. Plain `http` is accepted only for a server on the same computer.
API keys are kept in the system keychain (macOS Keychain, Windows Credential Manager), not in a file.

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

`make qa` runs the formatters, Clippy, the type check, Biome and all tests, then builds the interface.
`make olc` is the quick half of it, without the tests.

### Layout

```
src/                 interface (React + TypeScript)
tests/               interface tests (Vitest)
src-tauri/core/      logic without hardware: audio mixing, history, AI requests, model list
src-tauri/core/tests its tests
src-tauri/src/       the Tauri app: commands, audio capture, macOS bridge
src-tauri/swift/     system audio capture on macOS (ScreenCaptureKit)
website/             the landing page
```

The `core` crate has no dependency on audio devices or on Tauri, which is why its tests run anywhere.
The app crate around it only compiles on a system with the right audio stack; GitHub Actions builds it on macOS and Windows for every pull request.

### Releasing

```sh
./prepare-release.sh 3.0.1
git push origin main --tags
```

GitHub Actions builds the installers and attaches them to a draft release. `notarize.sh` notarizes a macOS `.dmg` if you have an Apple developer account.

## License

[MIT](LICENSE)
