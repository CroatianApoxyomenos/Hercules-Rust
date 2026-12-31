<p align="center">
  <img src="assets/icon.svg" width="128" height="128" alt="Hercules in Rust icon">
</p>

<h1 align="center">Hercules in Rust</h1>

<p align="center">
  A personal project: the 1997 Windows game <i>Disney's Hercules</i>, rewritten in Rust.<br>
  It plays with the files of your own copy of the game and lets you change them.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/CroatianApoxyomenos/Hercules-Rust?color=blue" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/version-0.1.0-blue" alt="Version 0.1.0">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Platform: Windows 10 | 11">
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/made%20with-Rust-orange?logo=rust&logoColor=white" alt="Made with Rust"></a>
  <a href="https://github.com/CroatianApoxyomenos/Hercules-Rust/commits/main"><img src="https://img.shields.io/github/last-commit/CroatianApoxyomenos/Hercules-Rust" alt="Last commit"></a>
  <a href="https://github.com/CroatianApoxyomenos/Hercules-Rust/stargazers"><img src="https://img.shields.io/github/stars/CroatianApoxyomenos/Hercules-Rust?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><sub>A personal, non-commercial fan project, not affiliated with or endorsed by Disney. The game, its characters, art, sound, music and films belong to their owners and are <b>not included</b>: you need your own copy. See <a href="NOTICE.md">Copyrights and credits</a>.</sub></p>

## Features

**The whole game**
- **All ten levels:** Training, Gauntlet, Forest, Thebes, Hydra, Medusa, Cyclops, Titans, Torment and the Vortex of Souls.
- **Everything round them:** menus, passwords, cheats, story cards, tally, demos, credits, sounds and speech.
- **Music and films** of the game CD, when you add them.
- **Keyboard and gamepad**, with keys you can change, and full screen.

**A little more than the original**
- **Level list:** the levels you have reached are kept, with their passwords.
- **Vases:** a paused level shows which of its four vases you have found.
- **Meg speaks** on the password screen. In the original for Windows she moves her mouth but is mute.
- **HD mode:** draws 1280x960 dots in full colour, with your own HD pictures or the original ones enlarged.

**Made to be changed**
- `--unpack` turns the packed game files into ordinary ones: PNG pictures, WAV sounds and text files for the story, the animations and what stands where.
- Films are ordinary AVI files.
- **Mods:** your changes can live in a folder of their own, switched on and off in F2.
- **Level editor:** F4 in a level moves, adds and removes enemies, coins and everything else that stands there.

It is a rewrite, not an exact copy: small differences from the original remain.

## Get it

You need the files `HERCULES.FS`, `ENG1.DLL`, `ENG3.DLL` and `TITLE.DLL` from your own copy of the game for Windows. They are in the folder where the game is installed. There are two ways to get the program.

### Option 1: the installer (easiest)

1. Download `Hercules-Rust-<version>-setup.exe` from the [Releases page](https://github.com/CroatianApoxyomenos/Hercules-Rust/releases).
2. Run it. It needs no administrator rights.
3. When it asks, choose `HERCULES.FS` in the folder of your game. It copies the four files next to the program.

You can also leave that empty and copy the four files next to `hercules.exe` later.

Windows SmartScreen may warn the first time, because the program is new and not signed: choose **More info → Run anyway**.

### Option 2: build it yourself

You need Windows 10 or 11 and [Rust](https://www.rust-lang.org/tools/install) (stable; tested with 1.100.1, gnu). Then:

```
git clone https://github.com/CroatianApoxyomenos/Hercules-Rust.git
cd Hercules-Rust
cargo build --release
```

This makes `target/release/hercules.exe`. Copy the four game files next to it, or give their folder:

```
hercules.exe FOLDER [--mute] [--unpack] [--music TRACK2.WAV]
```

Run the tests with `cargo test`. Most need the four game files in a folder `payload/` and are passed over without them. `release.iss` builds the installer with Inno Setup 6.

### Music and films

The music was audio track 2 of the game CD. Put a WAV recording of that whole track beside the game files as `TRACK2.WAV`, or name it with `--music`. The films are taken from an image of the CD, see [Films](#films). Without `ENG3.DLL` the three running levels (Gauntlet, Cyclops, Torment) are passed over.

## Play

F1 shows the keys, F2 the options, F3 the levels you have reached, F4 the [level editor](#level-editor). "All levels are open" in F2 lets you choose every level in F3; your progress stays as it is. On Beginner the game ends after Titans, so Torment and Vortex stay closed there.

| Key | Action |
|---|---|
| Left, right | Run |
| Up, down | Change lane where a path leads in or out; down also crouches |
| Z | Jump. Ledges, bars and rope ends are caught automatically |
| C | Punch |
| X | Sword; puts the boulder down when carrying it |
| D | Hold for a power punch |
| S | Weapon |
| Up and X, while carrying | Throw the boulder or block into the screen |
| Down, near the top of a jump | Ground pound |
| On Pegasus | Arrows fly, X uses the sword or the chosen power, S chooses the power |
| Esc, Space or Enter | Pause |
| Alt+Enter | Full screen |

Finishing a level is enough to keep the next one, at this difficulty and the easier ones; the original asks for all four vases.

<details>
<summary><b>Hints for the levels</b></summary>

- **Training:** walk into the boulder to lift it. The tall rock after it can only be climbed from the boulder. Hit all the targets or break all the pots in front of a stone gate to open it.
- **Gauntlet, Cyclops, Torment:** he runs into the screen by himself. Left and right steer, up runs faster, down slower, Z jumps.
- **Forest, Nessus:** blows do nothing. Stand on the ledge above a wall so he runs into it, then drop on his back while he is stunned. When his bar is empty, use a full power punch.
- **Thebes, Minotaur:** blows do nothing. Ground pound near him to bring columns down on him, or throw the stone block from the street to its right at him.
- **Thebes, harpies:** the street stays closed until you have beaten seven of them.
- **Hydra:** step aside when a head comes down, then cut it with the sword near its mouth. Eight cuts end the fight.
- **Medusa:** stay behind a pillar and let her beams break it. Stand behind the mirror that falls down and the next beams go back to her.

</details>

## Change the game: the folder `data`

`hercules.exe --unpack` makes the folder `data` from the four files and starts the game from it. It never writes over a folder that is there. Change files, start the game again, and see the result. Keep a copy of the folder before you begin; to get one file back, rename `data` and unpack again.

| Path in `data` | What it holds |
|---|---|
| story.txt | Order of the levels, films around them, story cards, the words over the picture |
| sprites/side, run, title | Every character: one PNG for each picture, and frames.txt with its place and the boxes that hit |
| pictures | Full-screen pictures: story cards, menu, password screen, credits |
| sounds | Every sound and voice as WAV, by number. 1000 to 1021 is Meg on the password screen |
| sounds/banks | Which sounds each level knows and how loud they are; pieces of the CD track |
| animations | Which pictures follow each other and for how long |
| maps/LEVEL | things.txt: where everything stands. textures.png, textures2.png: the pictures the level is built from |
| panel | Health, letters and digits |
| tables, demo, map.bin, colours.cif | Numbers of the original: how things behave, recorded demos, shape and colours of the levels. Not made for editing |

Rules:

- PNG: any kind can be read. A sprite may get another size; correct `at` in frames.txt then. Clear dots stay clear. Sprites are painted with the 112 colours all levels share, so other colours become the nearest of them. Pictures may have any 127 colours but must be 320 wide; textures and panel must keep their size.
- New sprite pictures: add the PNG and a line in frames.txt, then use the number in animations.
- WAV: PCM, 8 or 16 bits. Only the number at the start of the name counts; a name that ends in `loop` goes on without end.
- Animations may become shorter, not longer. The shape of the ground, new kinds of enemies and rules need changes in `src/`.
- A file that cannot be read is named on the screen.

## Mods: the folder `mods`

A mod is a folder in `mods`, beside `data`. It has the same names as `data` but holds only the files you changed; everything else comes from `data`, which stays as it is. Example:

    mods/my-story/story.txt
    mods/my-story/sprites/side/HERO/HERCULES/0020.png
    mods/my-story/maps/FOREST/things.txt

Choose it with "Mod" in F2, in the main menu, then OK. One mod is on at a time. Mods need the folder `data`, so use `--unpack` once.

- A file counts as a whole: a `story.txt` or `frames.txt` in a mod takes the place of the one in `data`. A sound takes the place of the one with the same number.
- A mod may have its own `films` and `data-hd`. A small picture of a mod without an HD picture beside it is shown enlarged, whatever the dates of the files.
- A mod that cannot be read is left out, and the line below the picture says why. Correct it and press OK in F2 to try again.
- Only share mods that are all your own work. Files copied from `data` still belong to their owners.

## Level editor

F4 in a level opens it at the place where you are; the game waits. It needs the folder `data`. Training, Forest and Thebes are shown as in the game. Gauntlet, Cyclops and Torment are shown from above, with the ground in green; Hydra, Medusa, Titans and Vortex as an empty map from the side.

| Key | Action |
|---|---|
| Mouse | Click a thing to choose it, drag to move it |
| Arrows, wheel | Move the view, with Shift the arrows are faster |
| Tab, Shift+Tab | Next thing, the one before |
| Ctrl+arrows | Move the thing by one dot |
| Page Up, Page Down | Farther away or nearer; in the running levels higher or lower |
| Comma, Period | Another kind of thing |
| N, Delete, U | New one like the chosen one, take away, undo |
| Home, End | Look into another lane; in the running levels another way |
| Enter | Play the level with the changes, saved or not |
| S | Save |
| Escape | Back to the game |

Red marks are actors, blue ones objects, green ones effects and pickups, grey ones have no picture of their own. Many things go down to the ground when the level starts, so a picture may stand below its mark. Saving writes `things.txt` into the mod that is on, or into a new mod `my-mod` that is switched on; the version before is kept as `things.bak`. The shape of the ground cannot be changed here.

## HD graphics: the folder `data-hd`

When there is a folder `data-hd` beside the program, F2 has the switch "HD graphics". The game then draws 1280x960 dots in full colour. How it plays does not change, and you can switch at any time; the switch counts at once, without OK.

`data-hd` has the same names as `data`. Every PNG there is exactly four times as wide and high as its small one and may have any colours:

| Path in `data-hd` | What it holds |
|---|---|
| sprites/... /0001.png | The same picture as in `data`. made-for.txt tells which small picture it was made for |
| maps/LEVEL/textures.png, textures2.png | The pictures of the level (6144x2048 and 2048x1024). The small sheet beside each (.1x.png) tells what it was made for |
| panel | Health, letters and digits |
| pictures | Empty at first: put an HD story card or menu picture here, for example pictures/T015.png with 1280x1024 dots |

- What is missing is made from the small picture by smooth enlarging, so you can replace pictures one by one. Delete an HD picture to get the enlarged one.
- When you change a picture in `data`, yours is shown, also in HD. If you then change its HD twin too, the twin is shown: the last change counts.
- Dots of an HD picture are either seen or clear, not in between.
- An HD picture that cannot be read or has another size is left out.

No HD pictures are included. The mode was tried with the HD pack of [hercules-recompiled](https://github.com/obaidr1/hercules-recompiled) by obaidr1; it has no licence, so it is not passed on here.

## Films

`node tools/films.js Hercules.img films` takes the films from an image of the game CD (raw sectors, `.img` or `.bin`). It writes ordinary AVI files and leaves those alone that are there already. Escape or Space ends a film.

To change a film, edit its file or put another in its place. Only the number at the start of the name counts (`12-after-forest.avi`, `12.avi`). The picture must be Motion JPEG, in any size and speed; the sound must be PCM. With ffmpeg:

    ffmpeg -i new.mp4 -vf scale=640:480 -c:v mjpeg -q:v 3 -c:a pcm_s16le -ar 22050 films/12-after-forest.avi

A film you delete is passed over. Pictures are shown with 320x240 dots, like the game, or 1280x960 with HD graphics.

| Film | When |
|---|---|
| 1, 2, 3 | Start of the program; 3 also after the credits and after giving up |
| 18 | Before Training |
| 12, 13, 14, 17, 19, 25, 16 | After Forest, Thebes, Hydra, Medusa, Cyclops, Titans, Torment |
| 27, 15 | After Vortex on medium, on hard |
| 4, 8, 6, 20, 7, 10 | Game lost in Training or Gauntlet; Forest or Titans; Thebes or Medusa; Hydra; Cyclops; Torment or Vortex |
| 22, 21, 9 | The question whether to continue; yes; no |
| 11 | Every second time the menu is left alone |

Film 26, the first at the start, is not on the CD; the game shows it if you add one. The table shows the original order; change it in `data/story.txt`.

## Source files

| Path | Purpose |
|---|---|
| src/main.rs, ui.rs | Window, sound card, gamepad; help, options and level windows |
| src/menu.rs | Menus, story cards, tally, credits, demos and the order they run in |
| src/audio.rs | Mixer, speech, music |
| src/film.rs | Films |
| src/folder.rs, plan.rs, story.txt | The folder `data`, mods, the order of the story |
| src/editor.rs | The level editor |
| src/data.rs, map.rs, render.rs | File formats, level maps, the 320x240 renderer |
| src/hd.rs | The HD picture, drawn beside the small one by the same calls |
| src/level.rs, ent.rs, ais.rs, js.rs | What every level offers; things of a level; number rules taken over from JavaScript |
| src/play/ | Training, Forest, Thebes, Hydra, Medusa, Titans, Vortex |
| src/run/ | Gauntlet, Cyclops, Torment |
| src/bin/, tools/, js/ | The earlier JavaScript version and the comparison with it |

## Compare with the JavaScript version

The Rust version began as a port of an earlier one in JavaScript, which is in `js/`. Both versions play the same key presses with the same random numbers; picture, things, sounds and counters must be equal in every tick. Put the four game files in `payload/`, then for example:

    export QUIET=1   # only for the recorded runs 1, 3 and 5: drawing uses no random numbers
    node tools/keys.js run 1 out/run1.key
    node tools/keys.js fuzz 3 17 600 out/x.key   # random keys: level, seed, ticks
    bash tools/compare.sh out/*.key

`tools/cmprun.sh` does this for the running levels, `tools/menucmp.sh` for menus and sound, `tools/cmp.sh` for the renderer.

## Settings

Settings and the levels you have reached are kept in `%APPDATA%\hercules\settings.json`.

## Copyright and license

*Disney's Hercules*, its characters, art, sounds, voices, music and films are © Disney and the other owners named in [NOTICE.md](NOTICE.md). The original game was developed by Eurocom Entertainment Software and published by Disney Interactive and Virgin Interactive Entertainment. Nothing of it is included here, and please do not share files made with `--unpack` or `tools/films.js`.

The code of this project is under the MIT license, see [LICENSE](LICENSE). It covers only that code. The libraries in the program have their own licenses, see [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).
