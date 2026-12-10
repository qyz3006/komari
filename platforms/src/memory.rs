//! Best-effort process memory accounting, used for diagnostics only.

/// The amount of virtual memory the system has committed on behalf of this process.
///
/// This mirrors the `PagefileUsage` field of `PROCESS_MEMORY_COUNTERS` verbatim: "The Commit
/// Charge value in bytes for this process".
///
/// Commit charge, not working set size, is what answers "why did a 24 MiB allocation fail
/// while physical memory was still plentiful": the system commit limit is the sum of physical
/// memory and the page files, so commit charge can reach the limit while plenty of physical
/// memory is still free. Working set size cannot show that.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProcessCommitCharge {
    /// Commit charge for this process, in bytes.
    pub current: usize,
    /// Highest commit charge this process has reached, in bytes.
    pub peak: usize,
}

/// Queries this process's commit charge.
///
/// Returns `None` when the platform cannot answer the query or the query itself fails; callers
/// must treat the value as a diagnostic aid only and never branch behaviour on it.
#[cfg(windows)]
pub fn process_commit_charge() -> Option<ProcessCommitCharge> {
    use windows::Win32::System::{
        ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        Threading::GetCurrentProcess,
    };

    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: size,
        ..Default::default()
    };

    // SAFETY: `GetCurrentProcess` returns a pseudo handle that always refers to the calling
    // process and never needs to be closed, and `counters` is a live `PROCESS_MEMORY_COUNTERS`
    // whose `cb` is set to its own size, as `GetProcessMemoryInfo` requires.
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &raw mut counters, size) }.ok()?;

    Some(ProcessCommitCharge {
        current: counters.PagefileUsage,
        peak: counters.PeakPagefileUsage,
    })
}

/// Queries this process's commit charge.
///
/// Returns `None` when the platform cannot answer the query or the query itself fails; callers
/// must treat the value as a diagnostic aid only and never branch behaviour on it.
#[cfg(not(windows))]
pub fn process_commit_charge() -> Option<ProcessCommitCharge> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn process_commit_charge_reports_a_live_process() {
        let charge = process_commit_charge().expect("this process can be measured");

        assert!(charge.current > 0, "a running process commits memory");
        assert!(
            charge.peak >= charge.current,
            "the peak is never below the current value: {charge:?}",
        );
    }

    #[test]
    #[cfg(not(windows))]
    fn process_commit_charge_is_unavailable() {
        assert_eq!(process_commit_charge(), None);
    }
}
