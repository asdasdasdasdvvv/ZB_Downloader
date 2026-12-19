//! v12.14: Windows "untrusted mount point" protection (redirection trust).
//! Installers turn it on for themselves and a program they start at the end of
//! setup inherits it; then every user-made junction fails with WinError 448.
//! The GUI restarts itself through Explorer to drop the policy, and PATH is
//! cleaned of folders that cannot be opened (fsutil::sanitize_process_path).

use crate::procs::hidden;
use crate::win;
use std::time::{Duration, SystemTime};

const PROCESS_REDIRECTION_TRUST_POLICY: u32 = 16;

type GetPolicyFn = unsafe extern "system" fn(isize, u32, *mut u32, usize) -> i32;

/// Whether this process refuses user-made junctions (EnforceRedirectionTrust).
pub fn redirection_trust_enforced() -> bool {
    let p = win::dyn_proc("kernel32.dll", b"GetProcessMitigationPolicy\0");
    if p == 0 {
        return false; // Windows without this policy
    }
    let f: GetPolicyFn = unsafe { std::mem::transmute(p) };
    let mut v: u32 = 0;
    let r = unsafe { f(win::GetCurrentProcess(), PROCESS_REDIRECTION_TRUST_POLICY, &mut v, 4) };
    r != 0 && v & 1 != 0
}

/// Restarts the GUI through Explorer when it was started with redirection
/// trust enforced. Returns true when the caller should exit. A short-lived
/// stamp file prevents a restart loop.
pub fn relaunch_without_redirection_guard() -> bool {
    if !redirection_trust_enforced() || std::env::args_os().len() > 1 {
        return false;
    }
    let stamp = std::env::temp_dir().join("zb_downloader_relaunch.stamp");
    if let Ok(m) = std::fs::metadata(&stamp).and_then(|m| m.modified()) {
        if SystemTime::now().duration_since(m).unwrap_or(Duration::MAX) < Duration::from_secs(20) {
            return false; // already restarted once
        }
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let _ = std::fs::write(&stamp, win::local_time_string());
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    hidden(format!("{root}\\explorer.exe")).arg(exe).spawn().is_ok()
}
