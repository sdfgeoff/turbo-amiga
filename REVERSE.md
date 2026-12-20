# Turbo executable notes

Addresses below are hexadecimal offsets in the code hunk of the 81,812-byte executable from the supplied disk. The original file begins at OFS header block 923. To inspect a range with Capstone 5, run `uv run --with capstone==5.0.9 tools/disassemble.py 2e6 41a`. Start on an instruction boundary. Data and strings are interleaved with code.

## Loading and execution

The executable has three Amiga hunks. Code begins at file offset 0x28 and initialized data at 0x11bf0. The runtime copies them to 0x10000 and 0x30000, reserves zeroed storage at 0x39000, and applies the relocation groups at file offsets 0x11bc8 and 0x13720. The startup code at 0x107a4 establishes A4 at data + 0x7ffe. The first 106 six-byte entries in data are absolute jumps. For example, JSR -0x7ef6(A4) calls the random number routine at 0xc044.

The Rust runtime replaces library startup and calls the game's viewport, graphics bank and table initializers. It runs the game code on a Motorola 68000 interpreter, yielding at screen swaps, delays and input polling loops. The earlier Rust physics and generated traffic are no longer used.

| Offset | Recovered behavior |
|---|---|
| 0x174e, 0x18a8 | Load title, credits and mode artwork. The selection routine switches palette entries to highlight a mode. |
| 0x1468, 0x1632 | Instructions prompt and paged disk text |
| 0x88, 0x42c | Solo and local two-player setup |
| 0x144, 0x4de | Choose a random number modulo three, then call the map loader |
| 0xb0ca, 0xb17c, 0xaee4 | Select T1, T2 or T3, read starting coordinates, transpose the 16 by 256 tile array, then prepare per-tile flags |
| 0x7026, 0x7156 | Construct a player object and bind input, drawing and viewport callbacks |
| 0x7e96 | Starting lights and bell sequence |
| 0x2e6, 0x802 | Solo and split-screen race loops |
| 0x5b30 | Player update, including steering, acceleration, braking, collision processing and the fire input |
| 0x746a | Engine and pursuit sound selection. The moving engine period is 700 minus 15 times speed plus a player offset. |
| 0x76e2, 0x77c2, 0x789e | Changed score digits, speedometer and dashboard updates |
| 0x7bfa, 0x7dac | Create map markers, position them and test for a winner |
| 0x1bfe, 0x1d62, 0x1e58, 0x1f44 | End transitions, timeout, interruption and win presentation |
| 0xc284 | Keyboard event handling, including pause |
| 0xc67e, 0xb6ba | Compressed screen decoder and sprite bank loader |
| 0xbb4e | Swap front and back buffers |

## Race state

The active object list is at A4 minus 0x60a4. The solo loop saves the next link before calling each object's callbacks at offsets 0x12, 0x1e and 0x16 in three passes. Between passes two and three it calls 0x8ea6. The game supplies these callbacks, including the ones for computer traffic, weapons and collisions.

The player object has forward speed at +0x46, lateral speed at +0x48, speed limit at +0x4a and a pointer to a 68-byte driver record at +0x7a. The record holds distance at +0x0c and a status pointer at +0x16. Score is a long at status +2. The solo clock is a word at status +0x12. It starts at 99 and the code at 0x3b6 decrements it every twelve updates, testing the value before decrement for timeout.

The map is original artwork with separate sprite markers. Both modes pass 384 to 0x7dac. The signed distance quotient determines displacement from the marker's starting Y. A quotient greater than 128 triggers the finish. If both cars cross on one update the routine compares scores, awarding the second driver a tie. The original choice of winner is preserved.

## Host substitutions and validation

1. Rust implements the game's file and memory calls, planar blits, zero-result flag, palette writes and separate marker sprites. Five planes per screen give 352 by 232 pixels. The two display buffers are converted to RGBA for nearest-neighbor presentation.
2. The active-low fire button and four direction bits are supplied from the keyboard. Joystick hardware, modem play and system startup are omitted. Number keys bypass the instructions. F2 resets the game runtime.
3. The host seeds the original random generator. The race clock is paced at twelve updates per second based on the solo counter. Vertical blank delays use 60 Hz. Original wall-clock speed can vary by machine and scene.
4. Text normally drawn by the system uses a substitute 8 by 8 font. Sound playback uses converted samples and a set of preloaded pitches. Mixing, voice priorities, pitch changes and timing can differ from original hardware.
5. The tests exercise selection, instructions, race updates under varied inputs, pause, abort, timeout and both winner branches. Victory tests inject distance values and leave the finish comparison and transitions to the executable. Browser checks covered both modes. There has been no frame-by-frame or audio comparison against a running Amiga.
