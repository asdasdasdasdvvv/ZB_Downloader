//! Child processes: hidden windows, the tools environment, killing whole
//! process trees (v12.16: yt-dlp.exe is a bootloader whose python child kept
//! downloading after a plain kill) and the per-item stop registry (v12.6).

use crate::state::{lock, tools_dir};
use crate::win;
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

/// A command whose console window stays hidden.
pub fn hidden(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(program);
    c.creation_flags(win::CREATE_NO_WINDOW);
    c
}

/// yt-dlp / ffmpeg environment: tools first on PATH, UTF-8 Python output.
pub fn tool_env(c: &mut Command) -> &mut Command {
    let path = std::env::var("PATH").unwrap_or_default();
    c.current_dir(tools_dir())
        .env("PATH", format!("{};{}", tools_dir().display(), path))
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
}

/// Terminates pid and every process it started (and theirs). The tree is
/// read before anything is killed, so orphaned grandchildren are still found.
pub fn kill_process_tree(pid: u32) {
    let me = unsafe { win::GetCurrentProcessId() };
    if pid <= 4 || pid == me {
        return;
    }
    let snap = unsafe { win::CreateToolhelp32Snapshot(win::TH32CS_SNAPPROCESS, 0) };
    if snap == -1 || snap == 0 {
        kill_pid(pid);
        return;
    }
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut e: win::PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    e.size = std::mem::size_of::<win::PROCESSENTRY32W>() as u32;
    let mut ok = unsafe { win::Process32FirstW(snap, &mut e) };
    while ok != 0 {
        if e.pid != e.parent_pid {
            children.entry(e.parent_pid).or_default().push(e.pid);
        }
        ok = unsafe { win::Process32NextW(snap, &mut e) };
    }
    unsafe { win::CloseHandle(snap) };
    let mut order = vec![pid];
    let mut seen = std::collections::HashSet::from([pid]);
    let mut i = 0;
    while i < order.len() {
        if let Some(cs) = children.get(&order[i]) {
            for &c in cs {
                if c != me && c > 4 && seen.insert(c) {
                    order.push(c);
                }
            }
        }
        i += 1;
    }
    // Children first: the parent would otherwise exit and its PID could be reused.
    for p in order.into_iter().rev() {
        kill_pid(p);
    }
}

fn kill_pid(pid: u32) {
    unsafe {
        let h = win::OpenProcess(win::PROCESS_TERMINATE, 0, pid);
        if h != 0 {
            win::TerminateProcess(h, 1);
            win::CloseHandle(h);
        }
    }
}

// ---------------- stop registry ----------------

/// Cancellation flag of one running job (Go's context).
pub type Ctx = Arc<AtomicBool>;

pub fn cancelled(ctx: &Ctx) -> bool {
    ctx.load(Ordering::Relaxed)
}

#[derive(Default)]
struct Job {
    ctx: Ctx,
    pid1: u32, // yt-dlp
    pid2: u32, // ffmpeg / whisper / cover
    stopping: bool,
}

static JOBS: LazyLock<Mutex<HashMap<usize, Job>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn register_download(idx: usize) -> Ctx {
    let ctx: Ctx = Arc::new(AtomicBool::new(false));
    lock(&JOBS).insert(idx, Job { ctx: ctx.clone(), ..Default::default() });
    ctx
}
pub fn unregister_download(idx: usize) {
    lock(&JOBS).remove(&idx);
}
pub fn is_stopped(idx: usize) -> bool {
    lock(&JOBS).get(&idx).map(|j| j.stopping).unwrap_or(false)
}

/// Marks a job stopped, cancels it and kills its processes.
pub fn signal_stop(idx: usize) {
    let (p1, p2, ctx) = {
        let mut jobs = lock(&JOBS);
        let Some(j) = jobs.get_mut(&idx) else { return };
        j.stopping = true;
        (j.pid1, j.pid2, j.ctx.clone())
    };
    ctx.store(true, Ordering::Relaxed);
    if p1 != 0 {
        kill_process_tree(p1);
    }
    if p2 != 0 {
        kill_process_tree(p2);
    }
}

#[derive(Clone, Copy)]
pub enum Slot {
    Main,
    Second,
}

/// Records a running process for the stop button. If the job was stopped
/// meanwhile, the process is killed right away.
pub fn set_pid(idx: usize, slot: Slot, pid: u32) {
    let kill = {
        let mut jobs = lock(&JOBS);
        match jobs.get_mut(&idx) {
            Some(j) => {
                match slot {
                    Slot::Main => j.pid1 = pid,
                    Slot::Second => j.pid2 = pid,
                }
                j.stopping || cancelled(&j.ctx)
            }
            None => false,
        }
    };
    if kill {
        kill_process_tree(pid);
    }
}

/// Runs a command to completion and collects stdout+stderr, registering it
/// under idx so stop kills it (Go: exec.CommandContext + CombinedOutput).
pub fn combined_output(mut c: Command, job: Option<(usize, Slot, &Ctx)>) -> std::io::Result<Output> {
    if let Some((_, _, ctx)) = job {
        if cancelled(ctx) {
            return Err(std::io::Error::other("stopped"));
        }
    }
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let child = c.spawn()?;
    if let Some((idx, slot, _)) = job {
        set_pid(idx, slot, child.id());
    }
    child.wait_with_output()
}

/// Exit description like Go's *exec.ExitError ("exit status 1").
pub fn exit_text(o: &Output) -> String {
    match o.status.code() {
        Some(c) => format!("exit status {c}"),
        None => "killed".into(),
    }
}
