# Handoff

Where Sofa stands, for the next session. Read [MAP.md](MAP.md) first, then the ADRs it
points to, then `../../CLAUDE.md`.

## State (2026-12-15, 2.4.3 released)

- Sofa 2.4.3 is the native app (ADR-008) for Windows and, since 2.3, Linux (ADR-010), released
  from `main` as v2.4.3 with `Sofa-Setup-2.4.3.exe` and `Sofa-Setup-2.4.3-x86_64.AppImage`. It
  passes the automated QA run (87 checks), `cargo test --workspace` and
  `cargo clippy --workspace --all-targets` with no warnings. The 2.4 manual checks (M27 to
  M31) and M1, M16, M17, M23 were reported passed on the TV; none on Linux hardware.
- Sofa is a finished product from 2.3.0 on: a new release no longer deprecates the ones before
  it (the user's decision, 2026-11-28). The releases before 2.3.0 still say they are
  deprecated. 2.3.0's was marked before that decision; its title and banner were taken off on
  2026-12-01. The README's "Versions" lists 2.3.0 and later as supported.
- It installs itself (`Sofa-Setup-<version>.exe`), replaces Sofa 1.x keeping
  `%APPDATA%\sofa`, and uninstalls from Installed apps (`Sofa.exe --uninstall`).
- The 1.x features still missing are listed in `../../PRODUCT.md`, "Not yet in 2.x".

## Quick Resume (prototype, 2026-12-23, not released)

- A Steam or other library game with **Quick Resume** switched on in its options
  (`overrides.<id>.quickResume`, Windows only, off for every game) is held still 0.7 s after Sofa
  comes forward, with the processes it started (`freeze.rs`, `App::freeze_tick`). It stays held
  while another game runs, its card says Paused, and ✕ lets it go on. Starting a second game no
  longer asks to close it.
- When another game starts, the held ones give their memory back (`freeze::give_back`,
  EmptyWorkingSet on its own thread). Their commit stays, so the page file must have room.
- Never with anti-cheat software: the switch refuses a game whose folder holds some (`guarded`),
  and nothing is held while an anti-cheat service runs (`GUARDS`). Both go by names, so an online
  game with neither must be left off by the person.
- Everything goes on when Sofa quits, goes to the desktop, restarts or shuts the PC down, or when
  the game comes forward by itself (`thaw_front`). `cache\frozen.json` lists what is held, for the
  next start of a Sofa that was ended.
- Balatro (2026-12-23, held by `a_real_game_is_held_and_goes_on`, not through Sofa's own screen):
  held four times for 12 s, survived each. No CPU time while held; 579 MB of memory to 0; its window
  answered again in 2 ms, or 18 ms after giving its memory back. Its 803 MB of video memory stayed
  taken the whole time (nothing else wanted it, so whether Windows moves it out is not known).
- The Witcher 3 and Expedition 33 (2026-12-23, through Sofa itself, both at their main menus, RX 7800
  XT): PS held each, the second started with no question, and Resume swapped between them. The
  Witcher 3 gave back 2922 MB in 0.24 s; after 67 s held it was in front 0.26 s after the press and
  answered at 0.33 s; Expedition 33 at 0.17 s and 0.20 s (its memory was not given back then: since
  fixed, a swap between cards gives back too). Quitting Sofa let the held one go on. Video memory
  stayed taken (2906 and 3749 MB) with the card never full, so a full card is still untried.
- **A full card** (2026-12-23, RX 7800 XT, 16 GB): a test program with a window in front used 8, 11 and
  13 GB of textures while The Witcher 3 was held with 2.9 GB. Windows took only 0.26 GB from the held
  game; the program in front spilled into main memory instead (2.8 GB of its 11 GB). At 11 GB it drew 28
  frames in 5 s, against 75 with no held game; at 8 GB, where everything fits, 120 both ways. The game
  survived, answered at once and took its video memory back; no driver errors. So a held game costs the
  next one its video memory.
- **Sofa asks** (`App::frozen_in_the_way`, `freeze::in_the_way`) before starting a game when under 8 GB
  (half of a smaller card) is free and a held game keeps 1 GB or more: keep it paused (first, it loses
  nothing), close it, or cancel. What the next game needs is not known, so a small one asks too. Tried
  with both games held: none at 10.8 GB free, asked at 7.3 GB; Cancel and Close it did as they say.
- Fixed on the way (in 2.4.4 too): Enter on a keyboard in the search (`kb_enter`) opened a question
  without drawing it until the next key.
- Open: which games survive it, and how long a large game takes
  to answer again. Measure with `qa\quick-resume.ps1` (M35). Not made: the picture of the moment
  left on the card, Linux.

## New in 2.4.4

- **Full mouse support.** `view.rs` records what can be pressed as it draws
  (`App::hits`, `Hit`: tabs, tiles, options, quick menu controls, keys, results, the Desktop
  button; only the top layer's, with `Hit::Panel` so a click on its panel is not outside it).
  `App::mouse_moved` focuses what the pointer is over once the pointer shows (a tile only while
  it shows whole: `focus_shown` changes the focus without `reveal`, so nothing scrolls under the
  pointer); `mouse_click` presses it as ✕; `mouse_back` (right click) is Escape; `mouse_wheel`
  steps per 120. QA check H6.
- **Desktop** calls `shell::to_desktop`: the shell's window takes the foreground before Sofa
  minimizes, so no other program (a game client, in the report) gets it. The pointer is hidden
  only while Sofa is in front.
- Open: after Sofa is brought forward from Glassbar's dock by its bottom-edge hover, the pointer
  stops until a key is pressed (2026-12-15). Not from Sofa's input hooks (it happens with them
  removed) and not after Glassbar's launcher; being looked into in Glassbar.

## New in 2.4.3

- **A new icon**: a graphite couch on an amber tile, in place of 1.1's filled armchair on
  graphite (the user's pick of four, 2026-12-15). `assets/make_icon.py` draws `icon.png` and
  every size in `icon.ico` from the same shapes; run it again after changing them. The cached
  `sofa-icon.png` is rewritten on start because its size changed. The start-up screen shows the
  mark above the name.
- **A Desktop button for a mouse and keyboard** at the top right of Home (no layer open). The
  pointer was always hidden; now it shows once the mouse moves (`App::pointer`, the first
  report after the window appears is not a move), and any action puts it away again. The
  button shows with the pointer, or while no controller is connected; a left click calls
  `App::desktop`. On Windows `WM_MOUSEMOVE` and `WM_LBUTTONUP` go through `handle`, and
  `WM_SETCURSOR` shows the arrow or nothing; on Linux winit's `CursorMoved` and `MouseInput`,
  and `set_cursor_visible`. The mouse presses nothing else. QA H5 (the state line's `desk`).

## New in 2.4.2

- **Tiles that start a script** can name the program that ends up running
  (`overrides.<id>.program` in `sofa.json`, with `pause` optional; no screen for either yet).
  Every copy of it gets its own card, at start and whenever Sofa comes forward, and Close ends a
  process that stays after its window went (`App::end_tick`). With `pause` every copy is
  suspended while Sofa is in front, so it cannot read the controller behind it; Resume wakes the
  one chosen. A Sofa that died leaves it suspended until the next start. M34.
- Open: one launch of such a tile started a second copy while the first was open. Not
  reproduced; `--log` now records what was found at each launch.

## New in 2.4.1

- **No spinning pointer after start.** Windows shows its "starting" pointer from a launch until
  the program's first GetMessage; Sofa's loop only peeks (`PeekMessageW`,
  `MsgWaitForMultipleObjects`), so it stayed up, and over Sofa until the mouse moved. `main`
  now posts itself a WM_NULL and takes it with one GetMessage after showing the window (a
  WM_QUIT taken there is posted again), then hides the pointer. M32.
- **Lists go round.** Left or Right past either end of the quick menu or a Home row goes to
  the other end (`wrap_step` in `ui.rs`), so Power is one Left away when the menu opens. Only
  on a fresh press: `App::repeat` is set around `action` from the key's repeat flag or
  `Input::repeated` (the pad's repeats of a held button, from `poll`), so holding a direction
  stops at the end. The grid view still stops at its edges. QA E4, M33.

## New in 2.4.0

- **Quitting no longer crashes** (every exit did, exception 0x87A in KERNELBASE, since 2.0.0).
  The app was left in `main.rs`'s thread-local `APP` and dropped while Windows was ending the
  process. `main` now takes it out and shuts down in order: save, stop the ETW session,
  `App::shutdown` (stops and joins the `dualsense`, `media`, `discord`, `spotify` and `images`
  threads, a second at most; the DualSense read is cancelled with CancelIoEx), drop the app
  (Direct2D, DXGI), `shell::unwatch_foreground`, `platform::release_input`, the hotkey, the
  windows, CoUninitialize. QA Q6 quits 20 times. Linux dropped the app as a local already.
- **Open programs are matched to their tiles** (`library::identify`, `App::window_of`). Start
  menu entries with an app ID (RecompLauncher, Discord, Chrome) name their program only through
  their shortcut: `--scan` now saves it as `exe` in `startmenu.json` (optional key), and `Item`
  has `exe` (that, the entry's own path, or a RecompLauncher game's own file). `window_of` takes
  any window a Running card would give the item; a window nothing names, whose program started
  within a minute after Sofa launched something, is that item's (`library::launched_by`). QA
  R6 (WM_QA_OPEN, 0x8000 + 18; Linux pipe `open <window>`) uses only its own stand-in window.
- **Steam's Guide setting on Linux**: `crates/steam` counted only folders with `steam.exe`, so
  the Linux build never changed it. It now accepts `steam.sh` and asks Steam through its own
  command (`command_for`: `steam.exe`, Flatpak, Snap, `steam`). G16, G17.
- **Esc on Home's first tile opens the quick menu** (`App::escape`, both systems), so Quit and
  Power are reachable without a pad; Esc is Back elsewhere. Without a pad the hints show an Esc
  keycap (`Key::Esc`, `back_key`; a QA run keeps the pad's hints). QA E1 to E3.
- **Themes** (`Theme`, `THEMES`, `theme()`, `set_theme` at the top of `ui.rs`; setting
  `theme`): Graphite, Midnight, Paper, OLED, High contrast, drawn at once. The hero has its own
  wash (`hero_wash`, dark in Paper so light logos read). `themes_keep_text_readable` checks
  4.5:1 for every text level on every surface; Graphite's `t3` became `#948e84` for it. QA C10
  and `shots\24-theme-*.png`.
- **Polish**: the launch screen shows Back and, after 10 s, that nothing opened yet
  (`launch_slow`, state `launch:<id>:slow`, QA G4 and G5); Running cards drop closed windows
  within 2 s while Sofa is in front; focus stays in place when the focused tile goes.

## New in 2.3.2

- **Vulkan and OpenGL frame rates** (`perf::frames`): the session also enables
  Microsoft-Windows-DxgKrnl, read as PresentMon reads it: Blit_Info 166, Flip_Info 168 and
  FlipMultiPlaneOverlay_Info 252, PresentHistory_Start 171 and PresentHistoryDetailed_Start 215
  (flip-model tokens; present models 1, GDI, and 7, DirectComposition, are no game's frames),
  and Present_Info 184, the end of the kernel's present call. Keywords Base or Present with
  Base required, never Performance (it slows some Windows versions down). Every provider now
  gets an event-ID filter, so Windows drops the other events before writing them; DXGI's
  Present_Stop (43, 56) and D3D9's (2) are read too.
- Each frame counts once (`Frames`, as PresentMon matches them): a DirectX frame at its
  Present_Start, as before, and the kernel's events on the same thread until its Present_Stop
  belong to it. So does the first kernel present on another thread, within a second, while one
  of the process's DirectX presents has had none (a driver's thread). Any other kernel present
  is a frame of its own: Present_Info ends it, and the same step again (a second blit, flip or
  token) starts the next. Unit tests `each_frame_is_counted_once` and
  `present_events_are_read_as_presentmon_reads_them`.
- Seen on this PC (AMD RX 7800 XT, driver 32.0.32029, Windows 11 26100): AMD's drivers present
  windowed Vulkan and OpenGL through DXGI themselves, child windows too, so DXGI's events
  already carried their frames, and every DirectX present also shows its kernel side on the
  same thread, which the matching keeps from counting twice. With test windows paced at known
  rates, the opt-in test measured OpenGL 50, Vulkan 70, DXGI flip 90, DXGI blt 40 and Direct3D
  9Ex 30 frames a second, each its own rate. Presents that only the kernel tells of (drivers
  that skip DXGI, as NVIDIA's may for Vulkan and OpenGL) are covered by the unit tests alone:
  no driver here makes them in a window.

## Linux (new in 2.3.0)

- Sofa builds and runs on Linux (ADR-010): an X11 window (XWayland under Wayland) drawn with
  tiny-skia and swash, evdev pads (the PS button works over a game), the DualSense over hidraw
  for lights and mute, EWMH for focus, Running windows and the Steam push-down, desktop entries
  for apps, MPRIS, `pactl`, Discord's socket, rustls, sealed secrets. The Windows build is as it
  was before (the same QA run, clippy clean). Platform code lives in `app/src/linux/`; see CLAUDE.md.
- CI (`.github/workflows/linux.yml`) builds on Ubuntu 20.04, runs clippy, the tests and the
  Linux QA run (`qa/qa.sh`, the same 84 checks since 2.4) under Xvfb, packs
  `Sofa-Setup-<version>-x86_64.AppImage`, and attaches it to a published release.
- Not tried on Linux hardware: controllers, PS over a game on GNOME Wayland, Xorg and KDE, the
  lights, launching, sound, sleep (QA.md, LB2 to LB6 and LM1 to LM18).
- Gaps, in PRODUCT.md "Linux (2.3)": Wayland-native windows are invisible (a GNOME Shell
  extension is the fix), the guard sees only desktop and panel windows, no Ctrl+Alt+H, no
  gamescope, CPU drawing at 4K.

## New in 2.3.1

- **A Sofa started as administrator** cannot be stopped by the setup (it is not elevated), so
  2.3.0's setup failed with "os error 32". `install::install` and `install::uninstall` now
  stop other Sofas (`stop_others`), wait up to three seconds until the installed file is no
  longer held (`held`: a running program's file cannot be opened for writing) or no other
  Sofa.exe runs (`platform::running_except`), and otherwise return `Failure::StillOpen`;
  `main` asks to quit Sofa with Retry and Cancel. Nothing changes until it is gone.

## New in 2.3.0

- **Linux**, above.
- **Performance** (`perf.rs`, `Ctl::Perf`, `SheetKind::Perf`, `view.rs` `draw_overlay`): in the
  quick menu, CPU use, memory, and each card's use and video memory. Show on screen
  (`perfOverlay`) adds the overlay: one line (CPU, GPU, RAM, VRAM of the card with the most,
  FPS of the program in front) in a window of its own over every program. Windows: a layered,
  click-through, unowned topmost window (`SofaOverlay`), drawn by the same Direct2D device into
  a GDI-compatible bitmap and handed over with UpdateLayeredWindow, raised at each read. Linux:
  an override-redirect, click-through winit window with its own softbuffer surface, raised
  with XConfigureWindow. Read once a second and only while shown; the quick menu's card reads
  memory alone, Sofa's own screen is drawn again only when a number on it changed, and the
  overlay only when its numbers did.
- Sources: GetSystemTimes and `/proc/stat` for CPU; DXGI's adapters and PDH's
  `\GPU Adapter Memory(*)\Dedicated Usage` and `\GPU Engine(*)\Utilization Percentage`
  (summed per engine type, the busiest type taken, as Task Manager does), matched by LUID, on
  Windows; NVML and amdgpu's `mem_info_vram_*` and `gpu_busy_percent` on Linux. They are
  opened once on the short-lived `perf` thread (adding the PDH counters takes about half a
  second; a read after that, under a millisecond).
- **Frame rate** (`perf::frames`, Windows): an ETW real-time session, "Sofa frame rate", with
  Microsoft-Windows-DXGI (Present_Start 42, PresentMultiplaneOverlay_Start 55, minus
  DXGI_PRESENT_TEST) and Microsoft-Windows-D3D9 (Present_Start 1), raw QPC time stamps. It runs
  only while the overlay is up and never in QA; startup stops one left by a Sofa that was ended.
  Events arrive up to two seconds late, so a program's rate is the average over the last two
  seconds of its frames that arrived. Starting it needs Performance Log Users (or an elevated
  Sofa); `frames::allow` asks Windows with its administrator prompt, as Game Bar does. Chromium
  apps present from a helper process and get no rate; nor did Vulkan and OpenGL games whose
  drivers skip DXGI, until DxgKrnl's events ("New in 2.3.2").
  `cargo test --bin sofa frames_are_counted -- --ignored` checks it against whatever presents
  on the PC and prints each process's rate. QA U14 to U16.
- **Builds**: the release profile already had LTO, one code unit, `panic = "abort"` and
  stripped symbols; Linux builds also target x86-64-v2 (`.cargo/config.toml`).
- README: installing on Linux, connecting Discord and Spotify step by step, and "Versions".

## New in 2.2.2

- **Spotify's redirect has a port** (`spotify::REDIRECT`, `PORT`). The dashboard refuses
  `http://127.0.0.1/callback` ("This redirect URI is not secure"), with or without the path,
  although Spotify's documentation says to register a loopback redirect without a port. The
  setup now asks for `http://127.0.0.1:7632/callback`, and the sign-in listens on 7632 (any
  free port if it is taken). Spotify itself does not compare a loopback redirect's port: 2.2.1
  signed in on a random port against that registration.
- Spotify connected with a real account for the first time (M21). Playback from Music (M22) is
  still untried.

## New in 2.2.1

- **Resuming hands the screen over on release** (`App::resume`, `resume_tick`,
  `input::let_go`). Switching to a game on the ✕ press let it read ✕ as a fresh press
  (Assassin's Creed IV jumped; Steam Input also changes from its desktop layout to the game's
  as the game comes forward). The window now takes the focus 80 ms after no controller button
  and no key Sofa reads is down (`Input::anything_down`; keys tracked from WM_KEYDOWN and
  WM_KEYUP), or after 3 s if something stays down. Sofa losing the focus first cancels it.
- ✕ on a library tile whose program is open already resumes it (`App::window_of`: an app's
  own program, or a window whose program is in a game's folder), so Steam no longer does the
  switch with ✕ still down.
- QA: `Key` posts a key-up with a real key-up's flags (with lParam 0, TranslateMessage types
  its letter); R4 and R5 cover the wait; a QA run no longer drops its own keys while someone
  plays with a controller (`Input::key`'s pad filter is skipped in QA mode).

## New in 2.2.0

- PS on Home opens the **quick menu** (`Layer::Quick`, `ui.rs` "The quick menu" block,
  `view.rs` `draw_quick`): Now playing, Sound output, Volume, Microphone, Sleep timer,
  Controller light, Power. Anywhere else PS still goes Home; ○ on Home returns to the first
  tile. QA H4 changed and U1 to U13 were added.
- **DualSense output** (`input.rs`): lightbar, player light and mute LED, written by the
  `dualsense` thread between reads, only when `Lights` changed; the lightbar only while Sofa
  is in front and only after focus rested 0.7 s. The mute button (`WM_PAD_MUTE`) mutes the
  microphone from any app: in Discord while in voice, else Windows' default microphone.
- **Sound** (`audio.rs`): outputs, default output (policy config interface), volume (L2 and
  R2 now use the endpoint volume and show Sofa's own level in the top bar), microphone mute.
- **Now playing** (`media.rs`): Windows' media sessions on the `media` thread; the quick
  menu shows the track and art and controls it (Spotify has no TV interface for a browser).
- **Spotify** (`spotify.rs`, Music tab, Home's Music row): Liked Songs, playlists and saved
  albums from the Web API, played on this PC's Spotify app (`/me/player/play` with this PC's
  Connect device, Spotify started when closed). The person makes a Spotify app (Development
  Mode: the owner needs Premium since February 2026, five users) with the redirect
  `http://127.0.0.1:7632/callback` (since 2.2.2: the dashboard refuses a loopback redirect
  without a port, although Spotify's documentation says to register one that way); sign-in is
  PKCE in the browser answered on 127.0.0.1 at that port (any free port if it is taken); the
  refresh token is sealed with DPAPI in `music.spotify`. Playlists report `items` since
  February 2026 (`tracks` before): both are read. Connected with a real account on
  2026-11-27 (M21); playback (M22) not yet tried.
- **○ acting as ✕ fixed**: Steam's desktop layout turned ○ into Enter. While Sofa is in front
  with a pad it reads, other programs' synthetic keys that Sofa reads as actions are held back
  (`Hold::SofaKeys`, the same hook as YouTube). Holding every key there made Spotify show
  "not responding" on a second start; picking an app that is already open now switches to it.
- **Sleep timer**: epoch-based (`sleep_at`), a countdown dialog a minute before, then
  `platform::sleep`. A QA run never sleeps; `WM_QA_SLEEP` (0x8000 + 13) tests the warning.
- Colour from art (`gfx::tone`, computed when art is decoded) feeds the lightbar; the hero
  shows Steam's total play time and a running game's session length (process start time).
- Fixes: Sofa no longer lists itself; row counts of 0 are hidden; dialogs show keycaps;
  13 settings fit at 16:9, and longer sheets scroll by whole options.
- For anyone: text names the button on the controller in use (PS or Xbox button); with an
  Xbox pad, the first-run screen and Settings offer "Keep Game Bar off the Xbox button"
  (`UseNexusForGameBarEnabled` under HKCU Software Microsoft GameBar, setting `gameBarOff`);
  the Music tab shows only with Spotify installed or connected.

## New in 2.1.0

- Go to desktop, then PS: Sofa came to the front but stayed minimized. Fixed in `main.rs`
  (`ours()`: only Sofa's own messages wait while the app is busy).
- Running cards name the program from its file description and match Start menu apps by that
  name (Firefox and Chrome have app IDs, not paths); icons come from the program file.
- Streaming (ADR-009): Edge, Chrome, then Firefox; the launch screen covers the start; page
  zoom per screen; Chrome kiosk; brand tiles and hero; the controller as YouTube's remote,
  with other programs' synthetic input (Steam's desktop layout) held back meanwhile.
- Discord voice is back (`social.rs`, Social tab, Home row, Connect walkthrough), reading the
  1.x sign-in (ADR-003 met).
- Crunchyroll joins the streaming tiles.
- QA mode ignores the real controller.

## Next, in order

0. Linux: walk LB2 to LB6 and LM1 to LM18 on Ubuntu (GNOME, Wayland and Xorg) and on an
   Arch-based KDE system; then a GNOME Shell extension that lists and activates Wayland windows.
   Ask the tester who reported the Xbox button (2026-11) to try 2.4.0: LM7, with Steam both
   closed and open (the Linux Steam fix is unit tested only).

1. Walk the manual checks in QA.md on the TV with a DualSense (M1 to M15) and record them
   (2.1.0 was released before they were walked).
2. Try the new output reports on a real DualSense over USB and Bluetooth (M16, M17), the
   quick menu's sound output and Now playing (M18, M19), Connect Spotify and play from Music
   (M21, M22), and ○ with Steam open (M23).
3. Controller headphones taking the sound by themselves: endpoint notifications
   (IMMNotificationClient) on top of `audio.rs`.
4. Custom covers and uninstalling from Sofa (the `cover` override is already read).
5. Automate D1 to D4: a real Sofa in a window, PS posted as WM_PAD_HOME, then the foreground
   and minimized state checked (how this round's desktop bug was reproduced).
6. The performance overlay over real games (M26): its FPS against the game's own counter for a
   DirectX, a Vulkan and an OpenGL game, and over Sofa when PS brings it back. Then a Vulkan or
   OpenGL game on an NVIDIA card, whose presents only the kernel may tell of.

## Known issues

- The installer is unsigned: SmartScreen warns on first run.
- The demo animation in the README is recorded from the QA build (`shots\demo`, encoded
  with ffmpeg to `docs\demo.webp`).

## How to build and run

See CLAUDE.md. Short form, in PowerShell:

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;C:\tools\winlibs\mingw64\bin;$env:Path"
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\sofa-build\target"
cargo build --release
& "$env:LOCALAPPDATA\sofa-build\target\release\sofa.exe" --windowed
```
