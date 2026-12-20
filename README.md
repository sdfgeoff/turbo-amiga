# Turbo

This Rust port runs the race logic from the supplied 1988 Amiga disk. It uses the Rust m68k interpreter for the game's executable, a Turbo-specific runtime for display, files, keyboard input and audio, and Macroquad for OpenGL and WebGL. No Kickstart ROM, Amiga installation or network connection is required.

## Play

1. Open `dist/Turbo.html` in a WebGL browser, run `./dist/turbo` on x86-64 Linux, or open `dist/Turbo.exe` on x64 Windows.
2. Press **1** for solo or **2** for local split-screen at the title or mode selection screen. The original game selects a map.
3. To see the credits and instructions, wait for mode selection. Use Space for solo or hold Up and press Space for split-screen. At the instructions prompt, hold Left and press Space for Yes, or press Space for No. Up and Down page through the instructions. Space leaves them.
4. The map beside the solo view or between the two views shows progress to the finish. Watch the radar for police and slow down before corners.

| Action | Solo or right-hand red car in split screen | Left-hand blue car in split screen |
|---|---|---|
| Accelerate / brake | Up / Down | W / S |
| Steer | Left / Right | A / D |
| Fire | Space or Enter | F |

During a race, Escape or P pauses and resumes. F10 ends the race. F2 returns to mode selection. M toggles sound. Press F1 or Enter after a race to play again. Close the window or browser tab to quit. The original menu artwork still shows a modem. Only the two local modes are enabled.

## Build

Keep `Turbo (1988)(MicroIllusions)[cr PNA].adf` alongside Cargo.toml. The build script extracts the game and its assets from that specific revision. The resulting binaries contain original game material.

1. Use `cargo +stable run --release` on Linux or Windows. Linux needs ALSA development files for linking and an OpenGL desktop.
2. For the browser, run `rustup toolchain install 1.94.1 --profile minimal --target wasm32-unknown-unknown` and `./build-web.sh` with Python 3 and a POSIX shell. This generates the offline HTML file and a web directory for static hosting.
3. Run `cargo +stable test --release` to exercise the original routines. See [reverse engineering notes](REVERSE.md) for the recovered offsets, test scope and fidelity limits.

## GitHub Pages

1. Include the original ADF in the repository root so the runner can build the game. The published WebAssembly contains the game and its assets. The raw disk is outside the published directory.
2. In the repository's **Settings → Pages**, keep **Deploy from a branch** selected with the root of `gh-pages` as the source.
3. Push to the default branch or run **Deploy Turbo to GitHub Pages** from the Actions tab on that branch. The workflow publishes the web build to `gh-pages` and requests a Pages build. [Play Turbo](https://sdfgeoff.github.io/turbo-amiga/).
