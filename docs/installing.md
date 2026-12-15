# Installing what voigic needs

**Status: planned.** Milestone 2 builds this for the command line, milestone 3 for the window. Nothing on this page works yet. The design copies loomgic's `docs/installing.md` and its `runtime_install` slice (ADR 0005).

**The rule.** The voigic installer holds only voigic. voigic downloads other people's files from their official source onto the user's own computer, and never ships them. The user always has four choices: install it for me, show me the command and I run it, I have it already (point to it), not now. Nothing downloads without an explicit agreement (`--yes`). A licence that the user must accept needs its id too (`--accept <licence>`).

**What voigic needs.**

| What | Licence | Source | Size |
|---|---|---|---|
| Kokoro v1.0 model (ONNX) | Apache-2.0 | the official Kokoro release | about 330 MB with the voices |
| Kokoro v1.0 voices | Apache-2.0 | the official Kokoro release | in the figure above |
| espeak-ng | GPL-3.0 | the official espeak-ng GitHub release | to measure in milestone 2 |
| FFmpeg (only for MP3) | LGPL or GPL, by build | not installed by voigic | — |

voigic runs espeak-ng and FFmpeg as separate programs and never links them (ADR 0007). FFmpeg has several good sources and two licence flavours, so voigic finds it or shows the install command (`winget install Gyan.FFmpeg`), as loomgic does.

**Where it goes.** `~/.voigic/runtimes/<name>/<version>/`. No administrator rights, nothing outside that folder, and a program that the user installed is never touched. `doctor` looks in that folder first, then on the path.

**What is checked.** `libs/core/src/features/runtime_install/runtime_downloads.json` will pin, for each file and platform (windows, macos, linux; x86_64, aarch64), the version, the official address, the size and the sha256. A download that is not that file is thrown away and nothing is installed. The work is done beside the folder and moved in at the end, so a failure leaves nothing half-installed. A voice recipe names the sha256 of its model, so a changed model is refused there too.

**The commands (planned).**

```
voigic doctor [--json]               what is missing, with an installForMe plan for each
voigic install kokoro                what it would do (address, size, licence, folder); nothing happens
voigic install kokoro --yes [--json] installs; with --json one event a line: install.started,
                                       install.step (downloading, verifying, extracting),
                                       install.finished { ok } or install.failed { message }
voigic install espeak-ng --yes       the same for espeak-ng
```

**The device check.** After the installs, voigic speaks a 1-second test sentence and confirms that the audio is not silent. Silent output fails the check, with a message that says what to try. This is the failure that Kokoro Web hid.

**Not done.** Everything on this page. macOS and Linux pins come in milestone 7.
