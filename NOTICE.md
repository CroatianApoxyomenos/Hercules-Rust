# Copyrights and credits

This is a personal, non-commercial fan project. It is not affiliated with, endorsed by or sponsored by Disney or any other company named here. All trademarks belong to their owners.

## The original game

*Disney's Hercules* (the 1997 action game for Windows), its characters, art, animation, sounds, voices, music, films, text and program belong to their owners. **None of its files are in this repository or in its releases.** You need your own copy of the game.

The credits of the game name:

| Part | Who |
|---|---|
| Hercules, the motion picture and its characters | © Disney |
| Publisher and production | Disney Interactive; Virgin Interactive Entertainment |
| Design, programming, graphics and sound | Eurocom Entertainment Software |
| Animation | Creative Capers Entertainment; Natterjack Animation Co., Ltd.; Yowza Animation Studios, Inc. |
| Ink and paint | Virtual Magic, USA |
| Songs of the motion picture | Music and original score by Alan Menken, lyrics by David Zippel. © 1997 Walt Disney Company and Wonderland Music Co., Inc. All rights reserved |
| Music for the game | Arranged and recorded by Rob Mounsey, Flying Monkey Inc. |

The full list of people is in the credits of the game, which this program shows too.

## What this project contains

The source code here was newly written, in JavaScript and then in Rust, after studying how the original program behaves, including by disassembling it. Remarks in the source name addresses of the original program as references. `js/names.json` lists names of files inside the game's archive, so that they can be found; `js/runs.json` and `js/runs3.json` are key presses recorded for tests of this project. The icon was drawn for this project.

The code is under the [MIT license](LICENSE), © 2026 CroatianApoxyomenos. That license gives no rights to anything of the original game.

## Others

| What | Who | Here? |
|---|---|---|
| Rust libraries built into the program (winit, softbuffer, cpal, gilrs, png, jpeg-decoder, libm and those they need) | Their authors; texts in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) | Built into the released program |
| Rust standard library | The Rust Project Developers and others, MIT or Apache-2.0 | Built into the released program; its notices are installed with it |
| MinGW-w64 and GCC runtime | Their authors; GCC parts under GPL 3 with the GCC Runtime Library Exception | Built into the released program |
| RNC ProPack, the packing of the films | Rob Northen Computing. `tools/films.js` has its own unpacker | No code of it |
| HD pictures the HD mode was tried with | The HD pack of [hercules-recompiled](https://github.com/obaidr1/hercules-recompiled) by obaidr1, art © Disney. That project says it enlarges with [IllustrationJaNai](https://github.com/the-database/MangaJaNai) (CC BY-NC-SA 4.0) and [HDcube](https://github.com/Venomalia/HDcube) | Not included: the pack has no license |
| Installer | Made with [Inno Setup](https://jrsoftware.org/isinfo.php) by Jordan Russell and Martijn Laan | Its setup program is part of the released installer |

If you own rights to something named here and see a problem, please open an issue.
