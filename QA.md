# Sofa QA

A release ships only when every automated check passes and the manual checks
have been walked on real hardware. Results for each release are recorded at the
bottom. Sections 1 to 5 are Windows; section 6 is Linux.

## 1. Automated UI run: `qa\qa.ps1`

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File qa\qa.ps1
```

Starts the release build with `--qa --size 1600x900`: its own data folder in
`%TEMP%\sofa-qa`, nothing launched, closed, installed or changed outside that folder,
no foreground hook, no topmost window. Drives it with posted keys, reads the state
line the app logs after every action, saves a screenshot per screen to `shots\` and
writes `shots\qa.txt`. Exit code 0 means every check passed.

| ID | Check |
| --- | --- |
| S1 | Starts and opens its window |
| S2 | First frame in under 1.5 s |
| W1 | First run shows the welcome screen, focus on Continue |
| W2 | The welcome screen's button layout cycles (and is saved) |
| W3 | Continue opens Home with the "Sofa is ready" notice |
| W4 | Setup is saved |
| L1 | The Start menu scan runs in the background and writes `startmenu.json` |
| L2 | The scan helper process exits when done |
| H1 | Home has rows and the library |
| H2 | Right moves along the row |
| H3 | Down moves to the next row |
| H4 | Back (○) on Home returns to the first tile |
| H5 | Moving the mouse shows the pointer and a Desktop button at the top right of Home; a press puts both away |
| H6 | The mouse over a tile focuses it; a right click goes back (then opens the quick menu), a click outside the menu closes it |
| E1 | A keyboard and no controller: Esc on Home's first tile, nothing open, opens the quick menu |
| E2 | Power is reachable in it with the arrows |
| E3 | Esc in the quick menu closes it |
| E4 | A fresh Right past its last control goes round to the first, and Left back again; a held direction stops at the end |
| U1 | PS on Home opens the quick menu, what is playing first (a made-up track in QA) |
| U2 | ✕ pauses what is playing |
| U3 | Right moves along the quick menu |
| U4 | R2 raises the volume a step (made-up devices in QA: nothing real changes) |
| U5 | The microphone mutes |
| U6, U7, U8 | The sleep timer starts at 30 minutes, steps up to 2 hours, then turns off |
| U9 | Sound output lists the outputs, the one in use in focus |
| U10 | Choosing an output switches the sound and returns to the menu |
| U11 | PS again closes the quick menu |
| U12 | The sleep timer warns a minute before the PC sleeps (QA message 0x8000 + 13) |
| U13 | Stay awake turns the timer off (a QA run never sleeps the PC) |
| U14 | Performance in the quick menu opens its panel: CPU, memory, each card's use and video memory |
| U15 | Show on screen shows the overlay in a window of its own (saved; in QA not topmost, no frame rate); `shots\23-performance-overlay.png` |
| U16 | and off again: the window hides |
| T1 | R1 walks the tabs and wraps (Games, Media, Music, Apps, Social, System, Home) |
| T2 | L1 goes back a tab |
| T3 | Back returns to Home |
| SP1 | The Music tab lists Liked Songs, playlists and albums (a made-up library in QA) |
| SP2 | ✕ plays it on this PC (QA plays nothing and says what would play) |
| SP3 | △ offers Play, Shuffle play and Open in Spotify |
| SP4 | Home has a Music row |
| C1 | Options opens Settings |
| C2 | Focus moves down the list |
| C3, C4 | Reduce motion switches on and off (saved) |
| C5 | Show hidden apps switches on |
| C6, C7 | Home button: Create + Options, then PS again (saved) |
| C9 | Controller light cycles: Game's colour, Amber, Off (saved as `controllerLight`) |
| C10 | Theme cycles through Midnight, Paper, OLED, High contrast and back to Graphite (saved as `theme`), drawn at once; Home in each one is `shots\24-theme-<key>.png` |
| C8 | Back closes Settings |
| K1 | Square opens search |
| K2 | Typing finds games and apps |
| K3 | Backspace deletes |
| K4 | On-screen keys type |
| K5 | Back closes the keyboard |
| I1 | Triangle opens the item menu |
| I2, I3 | Add to favorites, remove from favorites (saved) |
| I4 | Rename opens the keyboard with the name |
| I5 | Rename saves the name |
| I6 | An empty name brings the original back |
| G1 | Select shows the launch screen (nothing starts in QA) |
| G2 | Back leaves the launch screen |
| G3 | Launching records Jump back in |
| G4 | After 10 s with nothing open, the launch screen says it is taking a while (state `launch:<id>:slow`); `shots\12b-launch-slow.png` |
| G5 | and Back leaves it |
| R1 | PS from an app adds a Running card, first and focused |
| R2 | Triangle on Running opens its menu (Resume, Close, Force close) |
| R3 | A closed app loses its card (PS on Home checks the cards before the quick menu opens) |
| R4 | Select held on a Running card: the app waits until it is released |
| R5 | Released, the app comes forward (a game given the focus with ✕ down reads a fresh press) |
| R6 | A library tile whose program is open already (QA message 0x8000 + 18 makes the focused tile stand for a stand-in window's program, as RecompLauncher's shortcut stands for `recomplauncher.exe`) switches to that window with a Running card: no launch screen, no second start |
| O1 | A second start hands over to the first and exits |
| P1 | Memory on Home under 150 MB |
| P2 | Idle CPU under 1 % of a core |
| P3 | Threads stay few (24 at most) |
| P4 | Memory is given back in the background |
| P5 | Draws again after giving memory back |
| Q1 | Quit Sofa is the last setting |
| Q2 | Quit Sofa closes it |
| Q3 | No welcome once set up |
| Q4 | Settings were kept |
| Q5 | Closing the window quits |
| Q6 | Quits cleanly 20 times in a row, Quit Sofa and closing the window in turn: exit code 0 each time (until 2.4 every exit ended in exception 0x87A) |
| X1 | QA touched nothing outside its folder (real settings, start with Windows, Steam's setting, shortcut, Installed apps) |
| X2 | No errors in the log |

## 2. Unit tests: `cargo test --workspace`

| Crate | What it checks |
| --- | --- |
| `crates/vdf` | The Rust VDF parser against 172 cases recorded from the original JavaScript (`tests/cases.jsonl`) |
| `crates/steam` | G1 to G17: the Steam settings editor, on a made-up `localconfig.vdf` in a temp folder, never a real Steam install |
| `app` | DualSense output reports (USB and Bluetooth layout, CRC-32, a mute-LED-only report leaves the lightbar alone), colour from art, sound output names and kinds, player names, Spotify's PKCE challenge (RFC 7636's example), sign-in answer parsing and Client IDs, Start menu matching, every theme's text at 4.5:1 or more on every surface, open programs matched to their items (a shortcut's program, a RecompLauncher game's own file, a game's folder, the same program in a new folder, common names such as `launcher.exe` never alone) and to what Sofa launched |

G1 to G15: a file without the key reads as on; turning it off adds the key with 0 and
changes nothing else; a file with the setting on reads 1; turning it off replaces only
the value; Windows line endings are kept; a file it cannot verify is refused; status
finds the account with the setting on; with Steam open and no permission to restart
it, nothing changes; with Steam closed the fix writes the file; the original is kept as
a backup; no temp file is left behind; running it again changes nothing; status then
reports it off; a missing Steam is reported, not guessed; a Linux Steam folder (`steam.sh`,
no `steam.exe`) is found and fixed (G16); Steam is asked through its own command: `steam.exe`,
Flatpak's `flatpak run com.valvesoftware.Steam`, Snap's `snap run steam`, or `steam` (G17).

## 3. Build, install, uninstall

| ID | Check |
| --- | --- |
| B1 | `cargo build --release` builds `sofa.exe` with its icon and version |
| B2 | Run as `Sofa-Setup-<version>.exe`, it installs per user without admin, replaces Sofa 1.x (keeping `%APPDATA%\sofa`) and starts Sofa |
| B3 | Installed apps lists Sofa with its version; the Start menu has Sofa; start with Windows points at the installed file |
| B4 | `Sofa.exe --uninstall --quiet` removes the program, shortcut, start with Windows and the Installed apps entry, and keeps the settings |
| B5 | With a Sofa started as administrator open, the setup (and Uninstall) says to quit it and offers Retry: Cancel changes nothing, Retry after quitting installs (or removes) |

## 4. On the desktop, with the installed app

Needs an unlocked desktop. A stand-in window plays the game.

| ID | Check |
| --- | --- |
| D1 | PS (from the controller thread) while another app is in front brings Sofa forward with that app first |
| D2 | Resume puts the app back in front and Sofa no longer covers it |
| D3 | Showing the desktop brings Sofa back within a second |
| D4 | Go to desktop lets the desktop stay; PS brings Sofa back |

## 5. Manual, on real hardware

These need a person, a TV and a controller.

| ID | Check |
| --- | --- |
| M1 | PS button from a running game opens Sofa with the game first; ✕ resumes it |
| M2 | With Steam's "Guide button focuses Steam" on, PS shows Sofa's one-time Steam notice and Steam does not stay in front |
| M3 | With that setting off, PS opens Sofa with no flicker |
| M4 | Go to desktop shows Windows; PS brings Sofa back |
| M5 | Battery level and charging show in the top bar; a low battery shows a notice |
| M6 | Xbox controller: A selects, B goes back, Guide goes home; Nintendo layout swaps A and B |
| M7 | Netflix opens full screen in the chosen browser; YouTube opens in its TV interface |
| M8 | Moving quickly across a long row stays smooth on the TV |
| M9 | With Steam's setting on and Steam open: Fix it now restarts Steam in the background, and the PS button no longer brings Steam forward |
| M10 | With that setting on and Steam closed: starting Sofa turns it off and says so |
| M11 | A game that exits on its own brings Sofa back with nothing in Running |
| M12 | Sleep from System, wake the PC: Sofa is in front and draws |
| M13 | YouTube: Sofa's launch screen, then YouTube's own screen, no browser window or "press Esc" bubble; D-pad, Cross and Circle move, select and go back, Square plays and pauses, with Steam running and without |
| M14 | Discord: Home shows your channel with Mute, Deafen, Leave and recent channels; Mute flips at once and Discord agrees; a server's sheet joins a channel |
| M15 | A Running card for a browser shows the browser's name and icon; the hero shows the page |
| M16 | The lightbar takes a game's colour after focus rests on it, and does not change while moving quickly along a row (no lag over Bluetooth) |
| M17 | The mute button mutes the microphone from inside a game, its LED lights; in a Discord voice channel it mutes you in Discord |
| M18 | Quick menu: Sound output switches between the TV and headphones, and a game or video keeps playing on the new output |
| M19 | Quick menu: Spotify playing shows its track and art; ✕ pauses, L1 and R1 skip |
| M20 | Sleep timer: over a game, Sofa comes forward a minute before; Stay awake returns to the game; left alone, the PC sleeps |
| M21 | Connect Spotify with a real app: the browser opens once, Sofa comes back with "Spotify connected"; Music lists the library with covers |
| M22 | ✕ on a playlist plays it in the Spotify app on this PC, starting Spotify when it is closed; Sofa stays in front |
| M23 | With Steam open (desktop layout on), ○ on Home goes back and never opens the focused tile, on a DualSense and on an Xbox pad |
| M24 | Xbox pad: the first-run screen and Settings offer "Keep Game Bar off the Xbox button"; with it on, the Xbox button opens Sofa and not Game Bar; off again, Game Bar opens as before |
| M25 | A game in the background (Assassin's Creed IV): ✕ on its Running card, Resume in its menu, and Stay awake on the sleep warning bring it back without the game reading the press (the character does not jump) |
| M26 | Performance: CPU, GPU and video memory agree with Task Manager. With Show on screen, start a DirectX game: the overlay stays over it (borderless or windowed), over Sofa when PS brings it back, and over the desktop; its FPS agrees with the game's own counter or Game Bar's. The same for a Vulkan and an OpenGL game (an emulator counts), on an NVIDIA card too if there is one: the FPS shows, and is not doubled. Without Performance Log Users, Allow shows Windows' prompt, and after signing in again the frame rate shows |

New in 2.4:

| ID | Check |
| --- | --- |
| M27 | RecompLauncher open before Sofa starts: ✕ on its tile (Jump back in or Games) brings RecompLauncher's window forward with a Running card, no launch screen and no second copy. The same for a RecompLauncher game started from the launcher (its tile switches to the game), and for Discord opened from the desktop |
| M28 | Xbox pad, Steam open, its "Guide button focuses Steam" on: Guide brings Sofa forward and Steam goes back down at once; Fix it now restarts Steam, and after that Guide opens only Sofa (Big Picture and the overlay stay shut) |
| M29 | Keyboard only, no controller connected: the hint bar shows Esc; Esc on Home's first tile opens the quick menu, the arrows reach Power, Enter opens it, and Quit Sofa quits; Esc elsewhere goes back; Esc in the menu closes it |
| M30 | Quit Sofa from Settings and from the quick menu's Power, ten times: no crash dialog, and Event Viewer (Windows Logs, Application) has no new Sofa.exe error 1000 |
| M31 | Each theme on the TV from the couch: text readable, the focused tile clear, Paper usable in a bright room, OLED black where the TV is black; switching draws at once |
| M32 | Another program in front, Sofa closed: start Sofa from the Start menu and keep the mouse still. No spinning "starting" pointer stays over Sofa |
| M33 | DualSense: Left on the quick menu's first control goes to Power, Right on Power to the first; on a Home row the same between its first and last tile; holding a direction stops at the end |
| M34 | A tile with `program` and `pause` in `sofa.json`: open its program, press PS. The program stands still and silent, moving in Sofa does nothing in it, its card carries the tile's name; Resume continues it, Close ends it with no process left. Two copies open: two cards, both held |
| M35 | Quick Resume: switch it on for an offline game, play, press PS. After a second it is silent, uses no CPU, and its card says Paused. Start another game: no question while the graphics card has 8 GB free (half of a smaller one), else Sofa asks to keep or close the paused one. Come back: the first goes on where it was. `qa\quick-resume.ps1 -Name <program>` shows memory and video memory. Quit Sofa, Go to desktop and Alt+Tab each let it go on |

## 6. Linux

### Automated UI run: `qa/qa.sh`

```bash
xvfb-run -a -s "-screen 0 1920x1080x24" bash qa/qa.sh target/release/sofa shots/linux
```

The same 87 checks as `qa\qa.ps1`, with the same names, run by the Linux workflow
(`.github/workflows/linux.yml`) on every push under Xvfb. Sofa runs with `--qa --size
1600x900`: its own folder in `$TMPDIR/sofa-qa`, no window-manager watch, nothing launched,
installed or changed outside that folder. The run drives it through the QA control pipe
(`$TMPDIR/sofa-qa/control`: `key Down`, `type text`, `down Enter`, `up Enter`, `home`, `trim`,
`sleep`, `run <window>`, `shot <name>`, `quit`), reads the same state line, and saves Sofa's
own frames to `shots/linux/` (uploaded with the AppImage as the `sofa-linux` artifact). Where
Linux differs:

| ID | On Linux |
| --- | --- |
| L1 | The desktop entries are listed in the background (`cache/startmenu.json`): the run adds three made-up ones (a game, a player, an app) to its own `XDG_DATA_DIRS`, and the game must be in Games with its SVG icon drawn to a PNG |
| R1 to R6 | The stand-in window is an `xmessage` (R6: the control pipe's `open <window>`) |
| P1 to P4 | Resident memory (`VmRSS`), CPU time and threads from `/proc` |
| Q5 | The session ending (SIGTERM) saves and quits |
| Q6 | Quit Sofa and SIGTERM in turn, 20 times: exit code 0 each time |
| X1 | Untouched: `~/.config/sofa/sofa.json` and `key`, the autostart entry, the desktop entry, `~/.local/bin/sofa`, and Steam's setting in every `localconfig.vdf` |

### Unit tests and lints

`cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` run on
Linux in the same workflow. The Linux-only tests: Figtree layout (trimming with an ellipsis,
wrapping to a line count, centring, glyphs), SVG arcs and rounded rectangles, image decoding
to premultiplied BGRA, desktop entry parsing and Exec field codes, Wine paths, `pactl`'s sinks
and volume lines, evdev and hidraw ioctl numbers, MPRIS player names, the desktop entry Sofa
installs, and the clock's format. From Windows the Linux build type-checks with
`cargo clippy --target x86_64-unknown-linux-gnu --no-default-features` (without HTTPS: its
`ring` cannot be compiled there).

### Build and install

| ID | Check |
| --- | --- |
| LB1 | The workflow builds `Sofa-Setup-<version>-x86_64.AppImage`, and the AppImage starts in QA mode under Xvfb |
| LB2 | Run once (after `chmod +x`), the AppImage installs to `~/.local/bin/sofa` with no root, adds Sofa to the app grid and starts it |
| LB3 | Running a newer setup AppImage replaces the installed copy, stopping the running Sofa, and keeps `~/.config/sofa` |
| LB4 | "Start Sofa when you sign in" writes `~/.config/autostart/sofa.desktop`; after signing in again Sofa starts full screen, in front |
| LB5 | The app grid's "Uninstall Sofa" action (or `sofa --uninstall`) asks, then removes the program, the desktop entry, the icon and the autostart entry, and keeps `~/.config/sofa` |
| LB6 | A build from source: `cargo build --release`, then `target/release/sofa --install` does the same as LB2 |

### Manual, on real hardware

These need a person, a TV, a controller and a Linux install: Ubuntu 24.04 with GNOME on
Wayland first, then Ubuntu on Xorg, and an Arch-based system with KDE Plasma (Wayland).

| ID | Check |
| --- | --- |
| LM1 | DualSense over USB and Bluetooth: D-pad, sticks, ✕ ○ △ □ (□ searches, △ opens options), L1 R1, L2 R2 volume, Options; the battery shows in the top bar |
| LM2 | Xbox pad (xpad) and an 8BitDo or Switch Pro pad: A selects, B goes back, X searches, Y opens options, Guide goes home |
| LM3 | PS from a Proton game (XWayland) brings Sofa forward with the game first; ✕ resumes it and the game does not read the press. Same on Xorg and on KDE |
| LM4 | PS over a Wayland app (GNOME Files) brings Sofa forward; the app has no Running card (a known gap) |
| LM5 | With `steam-devices` installed: the lightbar takes the game's colour after focus rests, the player light shows, the mute button mutes the default microphone with its LED lit, also from inside a game. Without it: buttons work, no lights, and the log says why |
| LM6 | Steam open with its desktop layout: ○ on Home goes back and never opens the focused tile |
| LM7 | Steam's "Guide button focuses Steam": with Steam closed, starting Sofa turns it off and says so; with Steam open, Fix it now restarts Steam; PS no longer brings Steam forward |
| LM8 | A Steam game from a native Steam and from Flatpak Steam starts from its tile; a desktop app (GNOME Files, a Flatpak app) starts from Apps; picking an open one switches to it |
| LM9 | A game that exits on its own brings Sofa back with nothing in Running |
| LM10 | YouTube in Chrome (deb) and in Firefox (Snap, Ubuntu's own): Sofa's launch screen, then YouTube's TV interface full screen; the D-pad, ✕ and ○ drive it, □ plays and pauses |
| LM11 | Quick menu: Sound output lists the TV by its own name and switches to headphones, a video keeps playing on the new output; volume and microphone mute change the system's own |
| LM12 | Quick menu: Spotify (deb, Flatpak or Snap) playing shows its track and art; ✕ pauses, L1 and R1 skip |
| LM13 | Sleep from System and the sleep timer suspend the PC; after waking Sofa is in front and draws |
| LM14 | Discord (deb or Flatpak): Connect, then Home shows your channel; Mute and Deafen follow at once |
| LM15 | Spotify Connect and ✕ on a playlist plays it on this computer's Spotify |
| LM16 | Go to desktop shows the desktop; PS brings Sofa back |
| LM17 | Moving quickly across a long row stays smooth on a 1080p TV; note the CPU on a 4K TV at 100 % scaling |
| LM18 | Performance: an NVIDIA card (proprietary driver) and an AMD card show their use and video memory as `nvidia-smi` and `amdgpu_top` do; an Intel card says it is not reported. The overlay stays over a Proton game on GNOME (Wayland and Xorg) and KDE |

## Results

### 2.5.0 (2026-12-23)

- Quick Resume (Windows, off for every game): a game switched on in its options stands still while
  Sofa or another game has the screen. Enter on a keyboard in the search now draws the question it
  opens.
- Unit tests and clippy on both targets: all PASS, no warnings.
- Automated UI run: 87 of 87 PASS, X1 included. One run of an earlier build failed C9 (the setting
  did not change); the later runs passed, and the cause was not found. The option itself was
  switched on and off in a QA run by hand: saved, and it says so.
- Linux's run on the Quick Resume PR: PASS.
- M35, in part, with The Witcher 3, Expedition 33 and Balatro at their main menus: held on PS, two
  held at once, resumed, the question at 7.3 GB free, Quit lets a held game go on.
- Build, install: `dist\Sofa-Setup-2.5.0.exe` (2.2 MB, version resource 2.5.0) installed over 2.4.4
  without admin, settings kept; Installed apps shows 2.5.0 and Sofa started from it.
- Not yet: Quick Resume during play and over hours, "Keep it paused" in the question with a real
  game, Alt+Tab and Go to desktop with a held game, the other manual checks.

### 2.4.4 (2026-12-16)

- The mouse works everywhere: moving onto a tile focuses it (only a tile that shows whole, so
  the shelf never scrolls away under the pointer), a click opens it (a tile cut off at the edge
  is brought in by the first click), and clicks press tabs, options in sheets and dialogs, the
  quick menu's controls, the keyboard's keys and search results. A right click is Escape, a click
  outside a sheet, dialog, keyboard or the quick menu closes it, and the wheel moves the focus
  (sideways with Shift or a tilt).
- Desktop hands the screen to the desktop itself (it went to the next window, a game client
  that then held the mouse), and the pointer is hidden only while Sofa is the window in front.
- Unit tests and clippy on both targets: all PASS, no warnings.
- Automated UI run: 87 of 87 PASS (new: H6), X1 included.
- Build, install: `dist\Sofa-Setup-2.4.4.exe` (2.2 MB, version resource 2.4.4) installed over
  the 2.4.3 debug build without admin; Installed apps shows 2.4.4 and Sofa started from it.
- Not yet: the mouse on the TV (hover, clicks, wheel), Linux's run on the PR, the manual checks.

### 2.4.3 (2026-12-15)

- A new icon (graphite couch on an amber tile) in the program, the installer, the AppImage, the
  top bar and the welcome screen; the start-up screen shows the mark above the name.
- A Desktop button at the top right of Home for a mouse and keyboard: it shows once the mouse
  moves (with the pointer) or while no controller is connected, and a press puts it away (H5).
- Unit tests and clippy on both targets: all PASS, no warnings.
- Automated UI run on the 2.4.3 build with the Desktop button: 86 of 86 PASS (new: H5), X1
  included.
- Build, install: B1 to B3 PASS, again on the build with the Desktop button. `dist\Sofa-Setup-2.4.3.exe` (2.2 MB, version resource 2.4.3)
  installed over 2.4.2 without admin; the installed file is the setup's, Installed apps shows
  2.4.3, the Start menu shortcut is there, `%APPDATA%\sofa` kept, and Sofa started from it. No
  Run key, as "Start Sofa with Windows" is off in these settings.
- Linux: 86 of 86 PASS on the PR and in the release workflow.
- Not yet: the manual checks on real hardware.

### 2.4.2 (2026-12-13)

- A tile can name the program its script ends up starting (`program`), and hold it while Sofa is
  in front (`pause`).
- Unit tests and clippy on both targets: all PASS, no warnings. Opt-in
  `suspend_holds_a_process_and_lets_it_go` PASS.
- Automated UI run on the 2.4.2 build: 85 of 85 PASS, X1 included.
- Manual, on real hardware (M34, one game started from a script): pause, silence and resume PASS,
  four times in a row; two copies both held, with a card each. The other manual checks were not
  walked.
- Build, install: `dist\Sofa-Setup-2.4.2.exe` installed; the installed file is the setup's, version and
  Installed apps show 2.4.2, and Sofa started from it.
- Linux, in the release workflow: 85 of 85 PASS. On the PR, C7 failed once and passed on a rerun.

### 2.4.1 (2026-12-08)

- Starting Sofa no longer leaves Windows' "starting" pointer (arrow and spinner) up. The loop
  only peeked at messages, and Windows ends that pointer at a program's first GetMessage; it
  stayed until Windows gave up, and over Sofa until the mouse moved. Checked by reading, not
  reproduced in a run: M32 is on the manual list.
- Lists go round: Left or Right past either end of the quick menu or a Home row goes to the
  other end, on a fresh press only (`wrap_step`, `App::repeat`, `Input::repeated`); a held
  direction stops at the end. QA E4, unit test `lists_wrap_on_a_fresh_press_only`.
- Unit tests and clippy on both targets: all PASS, no warnings.
- Automated UI run on the 2.4.1 build: 85 of 85 PASS (new: E4), X1 included. Home: 69.4 MB
  working set, 87.2 MB private, 17 threads; 18.4 MB after giving memory back.
- Manual, on real hardware: not walked for this release (M32 and M33 new).
- Build, install: B1 to B3 PASS. `dist\Sofa-Setup-2.4.1.exe` (2.2 MB, version resource 2.4.1)
  replaced the installed 2.4.0: Installed apps shows 2.4.1, the installed file is the setup's,
  the Start menu shortcut and the start-with-Windows entry point at it, and Sofa 2.4.1 started
  from it. B4 not rerun.
- Linux, in the workflow on the PR: QA, clippy and tests PASS (AppImage job 6m25s).

### 2.4.0 (2026-12-01)

- Crash on quit: reproduced before the fix, a QA instance quit 20 times exited with 0x87A 20
  times (Event Viewer: 87 Sofa.exe errors with that code since 2.0.0, faulting module
  KERNELBASE.dll). After: Q6 20 of 20 exit code 0; a real instance (`--windowed --log`) closed
  3 times, exit code 0, every worker thread joined.
- Open programs: this PC's Start menu cache now names 73 of 138 entries' programs, among them
  RecompLauncher (`com.recomplauncher.app` → `recomplauncher.exe`), Discord and League of
  Legends. R6 PASS.
- Steam: this PC's accounts already have `Controller_CheckGuideButton` 0; no other Guide key in
  `localconfig.vdf` or `config.vdf`. G16 and G17 PASS. Linux Steam: unit tests only.
- Unit tests (`cargo test --workspace`) and clippy on both targets: all PASS, no warnings (new:
  open programs matched to items, slashes in RecompLauncher folders, launch attribution, every
  theme's contrast, unknown themes, G16, G17).
- Opt-in tests (`cargo test --bin sofa -- --ignored`): `frames_are_counted` PASS; the two
  input-hold tests failed in the release session, and failed the same way on 2.3.2's code: no
  window could be in front during that run (foreground window 0), so F24 never reached a queue.
  Their rerun at the desktop was on the manual list below.
- Automated UI run on the 2.4.0 build: 84 of 84 PASS (new: E1 to E3, C10, G4, G5, R6, Q6), X1
  included. Home: 68.7 MB working set, 88.1 MB private, 17 threads, 0 % idle CPU; 18.2 MB after
  giving memory back. An earlier run of the same code: 66.2 MB, 85.5 MB, 14 threads, 18.3 MB.
  The installed 2.3.2 with the same script: 67.3 MB, 84.7 MB, 14 threads, 18.0 MB.
- Manual, on real hardware: the person reported "Checks passed" for the list given before the
  release: M27 (RecompLauncher open before Sofa, a RecompLauncher game, Discord), M28 (Xbox pad
  with Steam open), M1, M16, M17 and M23 (DualSense), M29 (keyboard only), M30 (ten quits, no
  new error in Event Viewer), M31 (themes on the TV), and the opt-in input-hold tests at the
  desktop. Not walked: the other M checks, and the Linux LB and LM checks.
- Build, install: B1 to B3 PASS. `dist\Sofa-Setup-2.4.0.exe` (2.2 MB, version resource 2.4.0)
  replaced the installed 2.3.2: Installed apps shows 2.4.0, the installed file is the setup's,
  the Start menu shortcut and the start-with-Windows entry point at it, and Sofa 2.4.0 started
  from it. B4 not rerun.
- Linux, in the workflow (run 46576658660): 84 of 84 PASS, clippy and tests PASS. Home: 38.2 MB
  resident, 32.7 MB after giving memory back; first frame in 55 ms. The first runs on the
  branch found two things, both fixed before release: SIGTERM ended Sofa with exit 143 without
  saving (Q6; the signals were blocked after single_instance had started a thread), and the QA
  helper that returns to the first tile could press Esc there and open the quick menu (G1, G3).

### 2.3.2 (2026-11-28)

- The frame rate of Vulkan and OpenGL games (Microsoft-Windows-DxgKrnl's present events, each
  frame counted once; HANDOFF, "New in 2.3.2").
- Windows frame rate, the opt-in `frames_are_counted` with test windows paced at known rates on
  an AMD RX 7800 XT: OpenGL 50, Vulkan 70, DXGI flip 90, DXGI blt 40, Direct3D 9Ex 30, each
  exactly its rate (AMD's drivers present windowed Vulkan and OpenGL through DXGI). Kernel-only
  presents (drivers that skip DXGI): unit tests only. M26 over real Vulkan and OpenGL games:
  not walked.
- Unit tests (new: each frame counted once, present events read as PresentMon reads them) and
  clippy on both targets: all PASS, no warnings.
- Automated UI run: 76 of 76 PASS. Home: 67.4 MB working set, 88.5 MB private; first frame in
  82 ms.
- Build, install: B1 to B3 PASS. `dist\Sofa-Setup-2.3.2.exe` (2.1 MB, version resource 2.3.2)
  replaced the installed 2.3.1 while it ran: Installed apps shows 2.3.2, the installed file is
  the setup's, the Start menu shortcut and the start-with-Windows entry point at it, and Sofa
  2.3.2 started from it. B4 not rerun.

### 2.3.1 (2026-11-28)

- The setup and Uninstall no longer fail with "os error 32" when a Sofa started as
  administrator is open: they wait up to three seconds for it to close, then ask to quit it,
  with Retry and Cancel (`install::Failure::StillOpen`), and change nothing until it is gone.
- B5, the Cancel half, on this PC with the installed Sofa running as administrator: the setup
  showed "Sofa is still open, and this setup can't close it (it was probably started as
  administrator). Quit Sofa from its Settings, then choose Retry." after 3.3 s; Cancel left the
  installed file and the running Sofa as they were. The Retry half when the release was
  installed: the person quit that Sofa from its Settings and chose Retry, and the setup went on.
  Uninstall's prompt: not walked.
- Unit tests (new: a running program holds its own file; a file open for reading elsewhere is
  held; no file is not) and clippy on both targets: all PASS, no warnings. Linux workflow on
  the pull request: PASS.
- Automated UI run: 76 of 76 PASS. Home: 78.7 MB working set, 97.5 MB private, 17 threads,
  0 % idle CPU; 17.5 MB after giving memory back; first frame in 80 ms (2.3.0's runs measured
  67.4 and 68.7 MB; nothing on Home changed).
- Build, install: B1 to B3 PASS. `dist\Sofa-Setup-2.3.1.exe` (2.1 MB, version resource 2.3.1,
  the release's file) replaced the installed 2.3.0 once Retry was chosen: Installed apps shows
  2.3.1, the installed file is the setup's, the Start menu shortcut and the start-with-Windows
  entry point at it, and Sofa 2.3.1 started from it, no longer as administrator. B4 not rerun.

### 2.3.0 (2026-11-28)

- Windows, automated UI run: 76 of 76 PASS (new: U14 to U16; U15 and U16 check the overlay's
  own window). Home: 67.4 MB working set, 89 MB private, 14 threads, 0 % idle CPU; 17.6 MB
  after giving memory back; first frame in 79 ms. Home right after start measures 53.5 MB;
  opening Performance adds about 3.6 MB (PDH's GPU counters, kept open) and the overlay's
  window 0.6 MB.
- Windows frame rate: the opt-in `frames_are_counted` PASS, 42 frames a second for a program
  presenting about 41.6 (Claude's GPU process; this account is in Performance Log Users).
  Not yet seen over a game (M26).
- Linux, in the workflow (Ubuntu 20.04 container, Xvfb, run 46088710461): 76 of 76 PASS. Home:
  38.2 MB resident, 7 threads, 0 % idle CPU; 32.6 MB after giving memory back; first
  frame in 70 ms. LB1 PASS: `Sofa-Setup-2.3.0-x86_64.AppImage` (4.6 MB) built and
  started in QA mode.
- Unit tests and clippy (`--all-targets`; on Linux with `-D warnings`) on both systems: all
  PASS, no warnings (new: CPU time, card names, GPU use per engine type, the frame rate's
  arithmetic, video memory opening off the UI thread). The Linux target also type-checks from
  Windows.
- Build, install: B1 to B3 PASS with an earlier build of this branch (00:13, the same setup
  code): it replaced the installed 2.2.2, Installed apps shows 2.3.0, the Start menu shortcut
  and the start-with-Windows entry point at the installed file, and Sofa 2.3.0 started from
  it. The final build (`dist\Sofa-Setup-2.3.0.exe`, 2.1 MB, version resource 2.3.0) did not
  replace it: the Sofa running then had most likely been started as administrator, the setup
  (not elevated) could not stop it, and it said "Couldn't copy Sofa: The process cannot access
  the file because it is being used by another process. (os error 32)". Nothing changed. B4
  not rerun.
- Not walked: M1 to M26 for this release, and on Linux LB2 to LB6 and LM1 to LM18 (no Linux
  PC with a controller and a TV yet).

### 2.2.2 (2026-11-27)

- Automated UI run: 73 of 73 PASS. Home: 69 MB working set, 89.3 MB private, 16 threads, 0 %
  idle CPU; 17.5 MB after giving memory back; first frame in 81 ms.
- Unit tests and `cargo clippy --workspace --all-targets`: all PASS, no warnings (new: the
  setup's redirect names the port the sign-in listens on).
- M21 with a real Spotify app and account: the dashboard refused `http://127.0.0.1` and
  `http://127.0.0.1/callback` ("This redirect URI is not secure") and took
  `http://127.0.0.1:7632/callback`. With that registration Sofa 2.2.1 connected while signing
  in on a random port, so Spotify does not compare a loopback redirect's port. The library
  loaded: Home's Music row with Liked Songs, 11 covers saved. 2.2.2's own sign-in on 7632 was
  not repeated. M22 (playback) and the other manual checks: not walked.
- Build, install: B1 to B3 PASS. `dist\Sofa-Setup-2.2.2.exe` (2.1 MB, version resource 2.2.2)
  replaced the installed 2.2.1 and kept the Spotify sign-in: Installed apps shows 2.2.2, the
  Start menu shortcut and the start-with-Windows entry point at the installed file, and Sofa
  2.2.2 started from it. B4 not rerun.

### 2.2.1 (2026-11-27)

- Automated UI run: 73 of 73 PASS (new: R4 and R5; QA key presses now end with a key-up, and a
  run no longer drops its own keys while someone plays with a controller). Home: 68.5 MB
  working set, 91.9 MB private, 18 threads, 0 % idle CPU; 17.4 MB after giving memory back;
  first frame in 100 ms.
- Unit tests and `cargo clippy --workspace --all-targets`: all PASS, no warnings. The opt-in
  input tests were not rerun (the hold did not change).
- M25 on the TV, with a DualSense and Assassin's Creed Black Flag Resynced: ✕ on its tile (the
  game open, no card yet) and ✕ on its Running card after PS brought Sofa back. The game came
  forward 200 ms and 166 ms after the press, and the character did not jump. Resume in the △
  menu and Stay awake take the same path but were not walked. M1 to M24: not walked.
- Build, install: B1 to B3 PASS. `dist\Sofa-Setup-2.2.1.exe` (2.1 MB, version resource 2.2.1)
  replaced the installed 2.2.0: Installed apps shows 2.2.1, the Start menu shortcut and the
  start-with-Windows entry point at the installed file, and Sofa 2.2.1 started from it. B4 not
  rerun.

### 2.2.0 (2026-11-27)

- Automated UI run: 71 of 71 PASS (new: U1 to U13, C9, SP1 to SP4; H4 is now Back on Home,
  since PS on Home opens the quick menu; X1 also covers Game Bar's use of the Xbox button).
  Home: 64 MB working set, 86 MB private, 14 threads, 0 % idle CPU; 17.9 MB after giving
  memory back; first frame in 84 ms.
- Unit tests and `cargo clippy --workspace --all-targets`: all PASS, no warnings. The opt-in
  input tests (`cargo test --bin sofa -- --ignored`): 2 of 2 PASS (everything held for the
  streaming window; only the keys Sofa reads held while Sofa is in front).
- Build, install: B1 to B3 PASS. `dist\Sofa-Setup-2.2.0.exe` (2.1 MB, version resource 2.2.0)
  replaced the installed 2.1.0: Installed apps shows 2.2.0, the Start menu shortcut and the
  start-with-Windows entry point at the installed file, and Sofa 2.2.0 started from it. B4 not
  rerun.
- Manual checks M1 to M24: not walked for this release. The DualSense output reports follow Linux's
  hid-playstation layout and are unit tested, but were not yet seen on a real controller.

### 2.1.0 (2026-11-27)

- Automated UI run: 53 of 53 PASS (T1 now walks Social). Home: 66 MB working set, 86 MB private,
  17 threads, 0.94 % idle CPU (an XInput pad was connected: 60 Hz polling); 17.5 MB after giving
  memory back; first frame in 87 ms.
- Unit tests and `cargo clippy --workspace --all-targets`: all PASS, no warnings.
- D4 reproduced and fixed on the development PC with a scripted run (real app, not QA mode):
  before, PS made Sofa the foreground window but left it minimized; after, it is restored and
  in front. Cause: while busy, every window message was answered 0, WM_QUERYOPEN included.
- D1 with Firefox in front: the card reads "Firefox" with Firefox's icon (was the page title
  and a blank file icon).
- YouTube, full screen at 3440 x 1440 with Chrome: launch screen, then YouTube's splash and
  sign-in; PS brings Sofa back with a YouTube Running card. Chrome's kiosk mode (no "press Esc"
  bubble) is not yet seen on screen: M13.
- The controller in YouTube (first report: Cross did nothing): Steam's desktop layout sent arrows
  and Space for the pad, and the first remote gave way to it entirely. Now Sofa holds back other
  programs' synthetic input while YouTube's TV window is in front; the opt-in test
  (`cargo test --bin sofa -- --ignored`) PASS: another program's key is stopped, Sofa's passes,
  and keys pass again after.
- Build, install: B1 to B3 PASS. `dist\Sofa-Setup-2.1.0.exe` (1.9 MB, version resource 2.1.0)
  replaced the installed build: Installed apps shows 2.1.0, the Start menu shortcut and the
  start-with-Windows entry point at the installed file, and Sofa started from it. B4 not rerun.
- Manual checks M1 to M15: not walked for this release. An earlier build of it was tried on the
  TV (YouTube, where Cross did nothing); the fix below was not tried on the TV before release.
- Discord: with the sign-in Sofa 1.x saved, the Social tab lists the account's servers with
  their icons and Home lists the recent channels. Joining, muting and the Connect flow: M14.

### 2.0.0

- Automated UI run: 53 of 53 PASS. Home: 62 MB working set, 84 MB private, 17 threads, 0.3 % idle CPU; 17 MB working set after giving memory back; first frame in 80 ms.
- Unit tests: VDF 172 of 172 recorded cases, Steam G1 to G15, all PASS. `cargo clippy --workspace --all-targets`: no warnings.
- Build, install, uninstall: B1 to B4 PASS on the development PC. The setup replaced the installed Electron 1.3.0 in under 7 seconds: its processes, its Installed apps entry and its start-with-Windows entry were gone, `sofa.json` was unchanged, and Sofa 2.0.0 was running at 54 MB. `--uninstall --quiet` removed the program folder, shortcut, start-with-Windows and Installed apps entries and kept the settings; Sofa was then installed again.
- Desktop checks D1 to D4: not run. The PC was on its screen saver during the release run (input desktop "Screen-saver"), where no window can take the focus. Found and fixed on the way: with no window in front, Sofa now takes the focus back itself (with a 5 s back-off).
- Manual: not yet walked for 2.0.0.

### 1.3.0 (Electron)

- Automated UI run: 34 of 34 PASS. Steam settings editor: 15 of 15 PASS. Helper: 5 of 5 PASS.
- Build and install: B1, B2 and B3 PASS.

### 1.2.0 and 1.1.0 (Electron)

- Automated UI runs: 32 of 32 and 28 of 28 PASS. See the git history of this file for details.
