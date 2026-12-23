//! Quick Resume (prototype, Windows): a game the person marked stands still while Sofa or another
//! game has the screen, with its helper processes, and gives its memory back when another game
//! starts. Off for every game until switched on in its options, and never with anti-cheat software
//! around: that would look like tampering, and online games drop a player who stops answering.

use std::path::Path;

/// One process, by id and start time (Windows gives ids out again).
pub type Proc = (u32, u64);

/// Anti-cheat services: while one runs, nothing is held.
const GUARDS: [&str; 8] = [
    "easyanticheat.exe",
    "easyanticheat_eos.exe",
    "beservice.exe",
    "beservice_x64.exe",
    "vgc.exe",
    "eaanticheat.gameservice.exe",
    "faceitservice.exe",
    "sguard64.exe",
];

const GB: u64 = 1 << 30;

/// Whether a held game may slow the next one down: Windows leaves a held game its video memory
/// and moves the running one's into main memory instead. What the next game needs is not known,
/// so it is given 8 GB, or half of a smaller card. A game that holds under 1 GB is never in the
/// way. `room`: the card's free and total memory; what is not known counts as in the way.
pub fn in_the_way(room: Option<(u64, u64)>, held: Option<u64>) -> bool {
    room.is_none_or(|(free, total)| free < (8 * GB).min(total / 2)) && held.is_none_or(|h| h >= GB)
}

/// Whether a file or folder name belongs to anti-cheat software.
fn guard_name(name: &str) -> bool {
    let n: String = name.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
    ["anticheat", "battleye", "beclient", "punkbuster", "nprotect"].iter().any(|g| n.contains(g))
}

/// Whether a game's folder holds anti-cheat software (looked for three folders deep).
pub fn guarded(dir: &Path) -> bool {
    fn look(dir: &Path, deep: u32) -> bool {
        let Ok(entries) = std::fs::read_dir(dir) else { return false };
        entries.flatten().any(|e| guard_name(&e.file_name().to_string_lossy()) || (deep > 0 && e.file_type().is_ok_and(|t| t.is_dir()) && look(&e.path(), deep - 1)))
    }
    look(dir, 2)
}

/// `root` and everything it started, from (process, parent, start time). A parent's id may have
/// been given out again, so a child counts only when it started after its parent.
fn family_of(root: u32, all: &[(u32, u32, u64)]) -> Vec<Proc> {
    let Some(&(_, _, born)) = all.iter().find(|p| p.0 == root) else { return Vec::new() };
    let mut out = vec![(root, born)];
    let mut n = 0;
    while n < out.len() {
        let (parent, born) = out[n];
        for &(pid, ppid, at) in all {
            if ppid == parent && at >= born && !out.iter().any(|p| p.0 == pid) {
                out.push((pid, at));
            }
        }
        n += 1;
    }
    out
}

#[cfg(windows)]
mod sys {
    use super::{GUARDS, Proc, family_of};
    use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows::Win32::System::ProcessStatus::{EmptyWorkingSet, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::*;
    use windows::core::{s, w};

    /// Every process: id, parent, file name in lower case.
    fn processes() -> Vec<(u32, u32, String)> {
        let mut out = Vec::new();
        // SAFETY: a process snapshot read into a local entry, closed before returning.
        unsafe {
            let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
            let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(snap, &mut e).is_ok();
            while more {
                let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
                out.push((e.th32ProcessID, e.th32ParentProcessID, String::from_utf16_lossy(&e.szExeFile[..len]).to_lowercase()));
                more = Process32NextW(snap, &mut e).is_ok();
            }
            let _ = CloseHandle(snap);
        }
        out
    }

    /// Runs `f` on a process opened with `rights`; None when Windows refuses.
    fn with<T>(pid: u32, rights: PROCESS_ACCESS_RIGHTS, f: impl FnOnce(HANDLE) -> T) -> Option<T> {
        // SAFETY: the handle is closed once `f` is done with it.
        unsafe {
            let p = OpenProcess(rights, false, pid).ok()?;
            let out = f(p);
            let _ = CloseHandle(p);
            Some(out)
        }
    }

    fn born(pid: u32) -> Option<u64> {
        with(pid, PROCESS_QUERY_LIMITED_INFORMATION, |p| {
            let mut t = [FILETIME::default(); 4];
            let [created, exited, kernel, user] = &mut t;
            // SAFETY: the four times are locals.
            unsafe { GetProcessTimes(p, created, exited, kernel, user) }.ok()?;
            Some((u64::from(t[0].dwHighDateTime) << 32) | u64::from(t[0].dwLowDateTime))
        })?
    }

    /// The anti-cheat service running now, if any.
    pub fn guard_running() -> Option<String> {
        processes().into_iter().map(|p| p.2).find(|n| GUARDS.contains(&n.as_str()))
    }

    /// A window's process and everything it started.
    pub fn family(pid: u32) -> Vec<Proc> {
        let all: Vec<_> = processes().into_iter().filter(|p| p.2 != "steam.exe" && p.2 != "explorer.exe").filter_map(|(pid, parent, _)| Some((pid, parent, born(pid)?))).collect();
        family_of(pid, &all)
    }

    /// Stops a process (`on`) or lets it run again; whether Windows did.
    fn set((pid, at): Proc, on: bool) -> bool {
        if born(pid) != Some(at) {
            return false;
        }
        let name = if on { s!("NtSuspendProcess") } else { s!("NtResumeProcess") };
        with(pid, PROCESS_SUSPEND_RESUME, |p| {
            // SAFETY: both ntdll functions take a process handle and return a status.
            unsafe {
                let Ok(ntdll) = GetModuleHandleW(w!("ntdll.dll")) else { return false };
                let Some(f) = GetProcAddress(ntdll, name) else { return false };
                let f: unsafe extern "system" fn(HANDLE) -> i32 = std::mem::transmute(f);
                f(p) >= 0
            }
        })
        .unwrap_or(false)
    }

    /// Holds the processes still, the first (the window's own) first. Returns the ones held:
    /// none when the first could not be.
    pub fn hold(procs: &[Proc]) -> Vec<Proc> {
        match procs.split_first() {
            Some((&first, rest)) if set(first, true) => std::iter::once(first).chain(rest.iter().copied().filter(|&p| set(p, true))).collect(),
            _ => Vec::new(),
        }
    }

    /// Lets them run again, the window's own last (its helpers answer it at once).
    pub fn release(procs: &[Proc]) {
        for &p in procs.iter().rev() {
            set(p, false);
        }
    }

    /// Megabytes the processes hold in memory now.
    fn working_set(procs: &[Proc]) -> usize {
        let one = |&(pid, _): &Proc| {
            with(pid, PROCESS_QUERY_LIMITED_INFORMATION, |p| {
                let mut m = PROCESS_MEMORY_COUNTERS::default();
                // SAFETY: writes into a local of the size given.
                let ok = unsafe { GetProcessMemoryInfo(p, &mut m, std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32) }.is_ok();
                if ok { m.WorkingSetSize } else { 0 }
            })
        };
        procs.iter().filter_map(one).sum::<usize>() >> 20
    }

    /// Takes the processes' pages out of memory, so another game can have it: Windows writes the
    /// changed ones to the page file when it needs the room. Returns megabytes before and after.
    /// Takes a while for a large game: never on the window's thread.
    pub fn give_back(procs: &[Proc]) -> (usize, usize) {
        let before = working_set(procs);
        for &(pid, _) in procs {
            // SAFETY: takes a process handle with the rights it asks for.
            with(pid, PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA, |p| unsafe { EmptyWorkingSet(p) }.is_ok());
        }
        (before, working_set(procs))
    }
}

/// Linux: not yet (the option does not show there).
#[cfg(not(windows))]
mod sys {
    use super::Proc;

    pub fn guard_running() -> Option<String> {
        super::GUARDS.iter().find(|n| crate::platform::process_running(n)).map(|n| (*n).to_owned())
    }

    pub fn family(pid: u32) -> Vec<Proc> {
        super::family_of(pid, &[])
    }

    pub fn hold(_: &[Proc]) -> Vec<Proc> {
        Vec::new()
    }

    pub fn release(_: &[Proc]) {}

    pub fn give_back(_: &[Proc]) -> (usize, usize) {
        (0, 0)
    }
}

pub use sys::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_family_is_the_game_and_what_it_started() {
        // 20 started 21, which started 22. 30 names 20 as its parent, but is older: the id was
        // given out again. 40 is somebody else's.
        let all = [(20, 1, 100), (21, 20, 110), (22, 21, 120), (30, 20, 50), (40, 1, 130)];
        assert_eq!(family_of(20, &all), [(20, 100), (21, 110), (22, 120)]);
        assert!(family_of(99, &all).is_empty());
    }

    #[test]
    fn a_held_game_is_in_the_way_only_on_a_full_card() {
        let gb = |n: f64| (n * GB as f64) as u64;
        // Seen on a 16 GB card: The Witcher 3 held, 10 GB free. Then a fuller card.
        assert!(!in_the_way(Some((gb(10.0), gb(16.0))), Some(gb(2.9))));
        assert!(in_the_way(Some((gb(5.0), gb(16.0))), Some(gb(2.9))));
        // Balatro: closing it would not help.
        assert!(!in_the_way(Some((gb(5.0), gb(16.0))), Some(gb(0.8))));
        // Half of a smaller card is enough.
        assert!(!in_the_way(Some((gb(4.5), gb(8.0))), Some(gb(2.0))));
        assert!(in_the_way(Some((gb(3.5), gb(8.0))), Some(gb(2.0))));
        // Not known: ask, as before Quick Resume.
        assert!(in_the_way(None, None));
        assert!(!in_the_way(Some((gb(10.0), gb(16.0))), None));
    }

    #[test]
    fn anti_cheat_is_told_by_name() {
        for n in ["EasyAntiCheat", "EasyAntiCheat_EOS.sys", "BattlEye", "BEClient_x64.dll", "AntiCheatExpert", "EAAntiCheat.Installer.exe"] {
            assert!(guard_name(n), "{n}");
        }
        for n in ["Balatro.exe", "bin", "BeautyMode.dll", "steam_api64.dll"] {
            assert!(!guard_name(n), "{n}");
        }
    }

    /// A program with a child of its own and 600 MB in memory: both stand still, the memory is
    /// given back, and everything it held is as it was afterwards.
    /// `cargo test --bin sofa -- --ignored freeze --nocapture`
    #[cfg(windows)]
    #[test]
    #[ignore = "starts PowerShell processes"]
    fn a_held_family_gives_memory_back_and_goes_on() {
        let dir = std::env::temp_dir().join(format!("sofa-freeze-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("folder");
        let (parent, child) = (dir.join("parent.txt"), dir.join("child.txt"));
        let tick = |p: &Path| format!("[IO.File]::AppendAllText('{}', 'x')", p.display());
        let script = format!(
            "$c = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile','-Command',\"while (`$true) {{ {}; Start-Sleep -Milliseconds 50 }}\"
             $b = New-Object byte[] 629145600; (New-Object Random 7).NextBytes($b)
             $sha = [Security.Cryptography.SHA256]::Create(); $was = [BitConverter]::ToString($sha.ComputeHash($b))
             while ($true) {{ {}; if (Test-Path '{dir}\\check') {{ [IO.File]::WriteAllText('{dir}\\same', ([BitConverter]::ToString($sha.ComputeHash($b)) -eq $was)); Remove-Item '{dir}\\check' }}; Start-Sleep -Milliseconds 50 }}",
            tick(&child),
            tick(&parent),
            dir = dir.display()
        );
        let mut game = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &script]).spawn().expect("powershell");
        let wait = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
        let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
        for _ in 0..240 {
            if size(&parent) > 0 && size(&child) > 0 {
                break;
            }
            wait(250);
        }
        let procs = family(game.id());
        let held = hold(&procs);
        wait(300);
        let at = (size(&parent), size(&child));
        let t = std::time::Instant::now();
        let (before, after) = give_back(&held);
        let took = t.elapsed();
        wait(700);
        let still = (size(&parent), size(&child));
        std::fs::write(dir.join("check"), "").expect("check");
        let t = std::time::Instant::now();
        release(&held);
        while !dir.join("same").exists() && t.elapsed().as_secs() < 60 {
            wait(20);
        }
        let back = t.elapsed();
        wait(300);
        let same = std::fs::read_to_string(dir.join("same")).unwrap_or_default();
        let after_all = (size(&parent), size(&child));
        for &(pid, _) in procs.iter().skip(1) {
            crate::platform::end_process(pid);
        }
        let _ = game.kill();
        let _ = game.wait();
        let _ = std::fs::remove_dir_all(&dir);
        println!("{} processes, {before} MB then {after} MB in {took:?}; read back in {back:?}", held.len());
        assert!(held.len() >= 2 && held.len() == procs.len(), "held {held:?} of {procs:?}");
        assert!(at.0 > 0 && at.1 > 0 && still == at, "ran while held: {at:?} then {still:?}");
        assert!(before > 600 && after < before / 10, "{before} MB then {after} MB");
        assert_eq!(same, "True", "its memory changed");
        assert!(after_all.0 > still.0 && after_all.1 > still.1, "did not go on: {after_all:?}");
    }

    /// Holds a real game twice, without and with giving its memory back, and times how long its
    /// window takes to answer again. Always lets it go. With the game's process id:
    /// `$env:SOFA_FREEZE_PID = 1234; cargo test --bin sofa -- --ignored a_real_game --nocapture`
    #[cfg(windows)]
    #[test]
    #[ignore = "holds the running game named in SOFA_FREEZE_PID"]
    fn a_real_game_is_held_and_goes_on() {
        use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{SMTO_NORMAL, SendMessageTimeoutW, WM_NULL};
        let pid: u32 = std::env::var("SOFA_FREEZE_PID").expect("SOFA_FREEZE_PID").parse().expect("a process id");
        assert!(guard_running().is_none(), "anti-cheat software is running");
        let window = crate::shell::top_windows().into_iter().find(|&h| crate::shell::pid(h) == pid).expect("its window");
        let answers = |ms| {
            // SAFETY: an empty message with a time limit; the window may be gone, which fails.
            unsafe { SendMessageTimeoutW(HWND(window as *mut _), WM_NULL, WPARAM(0), LPARAM(0), SMTO_NORMAL, ms, None) }.0 != 0
        };
        let mut rounds = Vec::new();
        for give in [false, true] {
            let before = answers(5000);
            let held = hold(&family(pid));
            let quiet = !answers(1000);
            let memory = give.then(|| give_back(&held));
            std::thread::sleep(std::time::Duration::from_secs(12));
            let t = std::time::Instant::now();
            release(&held);
            let back = answers(30_000);
            println!("held {} processes, silent {quiet}, memory {memory:?} MB, answered again {back} in {:?}", held.len(), t.elapsed());
            rounds.push(before && !held.is_empty() && quiet && back);
            std::thread::sleep(std::time::Duration::from_secs(6));
        }
        assert_eq!(rounds, [true, true]);
        assert!(crate::shell::alive(window) && answers(5000), "the game did not survive");
    }
}
