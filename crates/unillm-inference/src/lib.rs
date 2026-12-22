//! Local runtime capability discovery and conservative inference resource limits.
//!
//! This crate does not yet load models or execute inference. Capability discovery
//! uses local system information only and performs no network access.

use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCapabilities {
    pub os_name: String,
    pub architecture: &'static str,
    pub logical_cores: usize,
    pub total_memory_bytes: u64,
    pub available_memory_bytes: u64,
}

impl HostCapabilities {
    /// Reads the current host's OS, CPU count, and memory information locally.
    pub fn detect() -> Result<Self, RuntimeConfigError> {
        let mut system = sysinfo::System::new();
        system.refresh_memory();

        let logical_cores = std::thread::available_parallelism()
            .map(usize::from)
            .map_err(|_| RuntimeConfigError::UnknownLogicalCoreCount)?;
        let total_memory_bytes = system.total_memory();
        let available_memory_bytes = system.available_memory();

        if total_memory_bytes == 0 || available_memory_bytes == 0 {
            return Err(RuntimeConfigError::UnknownMemory);
        }

        Ok(Self {
            os_name: sysinfo::System::name().unwrap_or_else(|| std::env::consts::OS.to_owned()),
            architecture: std::env::consts::ARCH,
            logical_cores,
            total_memory_bytes,
            available_memory_bytes: available_memory_bytes.min(total_memory_bytes),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionProfile {
    UltraLowMemory,
    Balanced,
    MaxPerformance,
    Mobile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionLimits {
    /// Advisory memory budget; it does not reserve memory from the operating system.
    pub memory_budget_bytes: u64,
    pub max_context_tokens: usize,
    pub max_batch_size: usize,
    pub worker_threads: usize,
}

impl ExecutionProfile {
    /// Derives conservative resource limits from current available host resources.
    pub fn limits(self, host: &HostCapabilities) -> Result<ExecutionLimits, RuntimeConfigError> {
        if host.available_memory_bytes == 0 {
            return Err(RuntimeConfigError::UnknownMemory);
        }
        if host.logical_cores == 0 {
            return Err(RuntimeConfigError::UnknownLogicalCoreCount);
        }

        let (memory_numerator, memory_denominator, context, batch, thread_cap) = match self {
            Self::UltraLowMemory => (1, 2, 512, 1, 2),
            Self::Balanced => (3, 4, 2_048, 1, usize::MAX),
            Self::MaxPerformance => (7, 8, 4_096, 4, usize::MAX),
            Self::Mobile => (2, 5, 1_024, 1, 4),
        };
        let memory_budget_bytes = host
            .available_memory_bytes
            .checked_mul(memory_numerator)
            .ok_or(RuntimeConfigError::MemoryBudgetOverflow)?
            / memory_denominator;
        if memory_budget_bytes == 0 {
            return Err(RuntimeConfigError::InsufficientMemory);
        }

        Ok(ExecutionLimits {
            memory_budget_bytes,
            max_context_tokens: context,
            max_batch_size: batch,
            worker_threads: host.logical_cores.min(thread_cap).max(1),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeConfigError {
    UnknownMemory,
    UnknownLogicalCoreCount,
    InsufficientMemory,
    MemoryBudgetOverflow,
}

impl fmt::Display for RuntimeConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownMemory => write!(f, "host memory information is unavailable"),
            Self::UnknownLogicalCoreCount => write!(f, "logical CPU count is unavailable"),
            Self::InsufficientMemory => {
                write!(f, "available memory is too low for a nonzero budget")
            }
            Self::MemoryBudgetOverflow => write!(f, "execution memory budget overflow"),
        }
    }
}

impl Error for RuntimeConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(memory: u64, cores: usize) -> HostCapabilities {
        HostCapabilities {
            os_name: "test".to_owned(),
            architecture: "test",
            logical_cores: cores,
            total_memory_bytes: memory,
            available_memory_bytes: memory,
        }
    }

    #[test]
    fn profiles_apply_memory_and_thread_caps() {
        let host = host(8_000, 12);
        let ultra = ExecutionProfile::UltraLowMemory.limits(&host).unwrap();
        let balanced = ExecutionProfile::Balanced.limits(&host).unwrap();
        let max = ExecutionProfile::MaxPerformance.limits(&host).unwrap();
        let mobile = ExecutionProfile::Mobile.limits(&host).unwrap();

        assert_eq!(ultra.memory_budget_bytes, 4_000);
        assert_eq!(ultra.max_context_tokens, 512);
        assert_eq!(ultra.worker_threads, 2);
        assert_eq!(balanced.memory_budget_bytes, 6_000);
        assert_eq!(balanced.worker_threads, 12);
        assert_eq!(max.memory_budget_bytes, 7_000);
        assert_eq!(max.max_batch_size, 4);
        assert_eq!(mobile.memory_budget_bytes, 3_200);
        assert_eq!(mobile.worker_threads, 4);
    }

    #[test]
    fn limits_reject_missing_resources() {
        assert_eq!(
            ExecutionProfile::Balanced.limits(&host(0, 4)),
            Err(RuntimeConfigError::UnknownMemory)
        );
        assert_eq!(
            ExecutionProfile::Mobile.limits(&host(1_000, 0)),
            Err(RuntimeConfigError::UnknownLogicalCoreCount)
        );
        assert_eq!(
            ExecutionProfile::UltraLowMemory.limits(&host(1, 2)),
            Err(RuntimeConfigError::InsufficientMemory)
        );
    }

    #[test]
    fn detects_local_host_capabilities() {
        let host = HostCapabilities::detect().unwrap();
        assert!(!host.os_name.is_empty());
        assert!(!host.architecture.is_empty());
        assert!(host.logical_cores > 0);
        assert!(host.total_memory_bytes >= host.available_memory_bytes);
        assert!(host.available_memory_bytes > 0);
    }
}
