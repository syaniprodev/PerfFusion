// Copyright (C) 2026 Zexshia
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.
//
// classify.rs - thread-name -> cluster classification rules.

/// Which core cluster a game thread should be pinned to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cluster {
    Little,
    Big,
    Prime,
    All,
    Skip,
}

/// Negative cache value: thread checked, not interesting.
pub const CACHE_SKIP: u8 = 4;

impl Cluster {
    pub fn cache_byte(self) -> u8 {
        match self {
            Cluster::Little => 1,
            Cluster::Big => 2,
            Cluster::All => 3,
            Cluster::Skip => CACHE_SKIP,
            // 5, not 4: 4 is CACHE_SKIP and 1..=3 is the "already matched"
            // range checked in tune.rs, so Prime must sit outside both.
            Cluster::Prime => 5,
        }
    }
}

/// Thread-name -> cluster rules.
///
/// Prime is usually 1 core (e.g. Snapdragon 1+3+4), so only the engine's
/// main thread lands there: `UnityMain` (Unity) or `GameThread` (Unreal).
/// tune.rs additionally keeps just ONE prime thread per process, so games
/// that spawn several `UnityMain`/`GameThread` threads do not pile them all
/// onto that single core.
///
/// Rendering threads (`RenderThread`, `ActualRenderingThread`, `RHIThread`,
/// `VulkanRHI`, `D3DRHI`) and Unreal's `AudioThread`/`StatsThread` go to the
/// big cluster instead: on a 1+3+4 SoC, several hot threads sharing three big
/// cores is far better than all of them fighting over one prime core.
/// Unreal worker pools go to big, not "all", so they do not drift onto the
/// little cores and take 3-5x longer to finish.
pub const THREAD_RULES: &[(&str, Cluster)] = &[
    ("GameThread", Cluster::Prime),
    ("UnityMain", Cluster::Prime),

    ("RenderThread", Cluster::Big),
    ("ActualRenderingThread", Cluster::Big),
    ("RHIThread", Cluster::Big),
    ("VulkanRHI", Cluster::Big),
    ("D3DRHI", Cluster::Big),
    ("AudioThread", Cluster::Big),
    ("StatsThread", Cluster::Big),
    
    ("UnityGfx", Cluster::Big),
    ("GLThread", Cluster::Big),
    ("VulkanThread", Cluster::Big),
    ("MainThread", Cluster::Big),
    ("DAVA::RhiThread", Cluster::Big),
    ("Mainloop", Cluster::Big),
    ("hwuiTask", Cluster::Big),
    ("TaskGraph", Cluster::Big),
    ("TaskGraphThreadHP", Cluster::Big),
    ("TaskGraphThreadSlightlyBelowNormal", Cluster::Big),
    
    ("AsyncReadManager", Cluster::All),
    ("AssetLoader", Cluster::All),
    ("UnityPreload", Cluster::All),
    ("Worker", Cluster::All),
    ("Job.worker", Cluster::All),
    ("mali-", Cluster::All),
    ("binder:", Cluster::All),
    ("Jit thread pool", Cluster::All),
    ("GThreadPool", Cluster::Big),
    ("GBackgroundPriorityThreadPool", Cluster::Big),
    ("GLargeThreadPool", Cluster::Big),
    ("GIOThreadPool", Cluster::Big),
    ("GImgMediaThreadPoolSlow", Cluster::Big),
    
    ("LogSender", Cluster::Little),
    ("LogSendManager-", Cluster::Little),
    ("FinalizerDaemon", Cluster::Little),
    ("HeapTaskDaemon", Cluster::Little),
    ("ReferenceQueueD", Cluster::Little),
];

/// kernel TASK_COMM_LEN - 1: /proc/<pid>/task/<tid>/comm is truncated to this.
pub const COMM_MAX: usize = 15;

/// /proc/<pid>/task/<tid>/comm is truncated to 15 chars by the kernel, so
/// patterns longer than that (e.g. "AsyncReadManager") must be truncated
/// too or they never match.
pub fn classify_thread(comm: &str) -> Cluster {
    for (pattern, cluster) in THREAD_RULES {
        let p = if pattern.len() > COMM_MAX {
            &pattern[..COMM_MAX]
        } else {
            pattern
        };
        if comm.starts_with(p) {
            return *cluster;
        }
    }
    Cluster::Skip
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreal_main_thread_goes_to_prime() {
        assert_eq!(classify_thread("GameThread"), Cluster::Prime);
    }

    #[test]
    fn unreal_render_threads_go_to_big() {
        for comm in [
            "RenderThread",
            "ActualRenderingThread",
            // kernel truncates comm to TASK_COMM_LEN-1 = 15 chars
            "ActualRendering",
            "RHIThread",
            "VulkanRHI",
            "D3DRHI",
            "AudioThread",
            "StatsThread",
        ] {
            assert_eq!(classify_thread(comm), Cluster::Big, "comm={comm}");
        }
    }

    #[test]
    fn unreal_task_graph_goes_to_big() {
        for comm in [
            "TaskGraph",
            "TaskGraphThreadHP",
            "TaskGraphThread", // truncated TaskGraphThreadSlightlyBelowNormal
        ] {
            assert_eq!(classify_thread(comm), Cluster::Big, "comm={comm}");
        }
    }

    #[test]
    fn unreal_worker_pools_go_to_big() {
        for comm in [
            "GThreadPool",
            "GBackgroundPrio", // truncated GBackgroundPriorityThreadPool
            "GLargeThreadPool",
            "GIOThreadPool",
            "GImgMediaThread",
        ] {
            assert_eq!(classify_thread(comm), Cluster::Big, "comm={comm}");
        }
    }

    #[test]
    fn unity_and_unknown_still_work() {
        assert_eq!(classify_thread("UnityMain"), Cluster::Prime);
        assert_eq!(classify_thread("RenderThread"), Cluster::Big);
        assert_eq!(classify_thread("UnityGfx"), Cluster::Big);
        assert_eq!(classify_thread("some_random_thread"), Cluster::Skip);
    }
}
