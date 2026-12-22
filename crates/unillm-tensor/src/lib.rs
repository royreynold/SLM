//! Tensor and mathematical operations for UniLLM.

pub use candle_core::Device;

/// Returns the CPU device used by the approved baseline backend.
pub fn cpu_device() -> Device {
    Device::Cpu
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_adapter_returns_cpu_device() {
        let device = cpu_device();
        assert!(matches!(device, Device::Cpu));
    }
}
