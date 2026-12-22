//! Tensor and mathematical operations for UniLLM.

use std::error::Error;
use std::fmt;

pub use candle_core::{Device, Tensor};

#[derive(Debug)]
/// Error returned when a tensor operation receives an unsupported rank or shape.
pub enum TensorError {
    InvalidRank {
        operation: &'static str,
        expected: usize,
        actual: usize,
    },
    ShapeMismatch {
        operation: &'static str,
        left: Vec<usize>,
        right: Vec<usize>,
    },
    Backend(candle_core::Error),
}

impl fmt::Display for TensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRank {
                operation,
                expected,
                actual,
            } => write!(
                f,
                "{operation} expects rank {expected} tensors, got rank {actual}"
            ),
            Self::ShapeMismatch {
                operation,
                left,
                right,
            } => write!(f, "{operation} shape mismatch: {left:?} versus {right:?}"),
            Self::Backend(error) => write!(f, "tensor backend error: {error}"),
        }
    }
}

impl Error for TensorError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Backend(error) => Some(error),
            _ => None,
        }
    }
}

/// Multiplies two rank-2 tensors without implicit broadcasting.
pub fn matmul(left: &Tensor, right: &Tensor) -> Result<Tensor, TensorError> {
    require_rank("matmul", left, 2)?;
    require_rank("matmul", right, 2)?;
    let left_shape = left.dims();
    let right_shape = right.dims();
    if left_shape[1] != right_shape[0] {
        return Err(TensorError::ShapeMismatch {
            operation: "matmul",
            left: left_shape.to_vec(),
            right: right_shape.to_vec(),
        });
    }
    left.matmul(right).map_err(TensorError::Backend)
}

/// Adds tensors with identical shapes; broadcasting is intentionally disabled.
pub fn add(left: &Tensor, right: &Tensor) -> Result<Tensor, TensorError> {
    if left.dims() != right.dims() {
        return Err(TensorError::ShapeMismatch {
            operation: "add",
            left: left.dims().to_vec(),
            right: right.dims().to_vec(),
        });
    }
    left.broadcast_add(right).map_err(TensorError::Backend)
}

fn require_rank(
    operation: &'static str,
    tensor: &Tensor,
    expected: usize,
) -> Result<(), TensorError> {
    let actual = tensor.dims().len();
    if actual != expected {
        return Err(TensorError::InvalidRank {
            operation,
            expected,
            actual,
        });
    }
    Ok(())
}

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

    fn tensor(values: Vec<f32>, shape: (usize, usize)) -> Tensor {
        Tensor::from_vec(values, shape, &cpu_device()).unwrap()
    }

    #[test]
    fn matmul_matches_deterministic_cpu_reference() {
        let left = tensor(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], (2, 3));
        let right = tensor(vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0], (3, 2));
        let result = matmul(&left, &right).unwrap();
        assert_eq!(result.dims(), [2, 2]);
        assert_eq!(
            result.to_vec2::<f32>().unwrap(),
            [[58.0, 64.0], [139.0, 154.0]]
        );
    }

    #[test]
    fn matmul_rejects_incompatible_shapes() {
        let left = tensor(vec![1.0, 2.0, 3.0, 4.0], (2, 2));
        let right = tensor(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], (3, 2));
        assert!(matches!(
            matmul(&left, &right),
            Err(TensorError::ShapeMismatch {
                operation: "matmul",
                ..
            })
        ));
    }

    #[test]
    fn matmul_rejects_non_matrix_inputs() {
        let vector = Tensor::from_vec(vec![1.0f32, 2.0], 2, &cpu_device()).unwrap();
        let matrix = tensor(vec![1.0, 2.0, 3.0, 4.0], (2, 2));
        assert!(matches!(
            matmul(&vector, &matrix),
            Err(TensorError::InvalidRank {
                operation: "matmul",
                expected: 2,
                actual: 1
            })
        ));
    }

    #[test]
    fn add_requires_matching_shapes_and_matches_reference() {
        let left = tensor(vec![1.0, 2.0, 3.0, 4.0], (2, 2));
        let right = tensor(vec![5.0, 6.0, 7.0, 8.0], (2, 2));
        let result = add(&left, &right).unwrap();
        assert_eq!(result.to_vec2::<f32>().unwrap(), [[6.0, 8.0], [10.0, 12.0]]);

        let mismatched = tensor(vec![1.0, 2.0], (1, 2));
        assert!(matches!(
            add(&left, &mismatched),
            Err(TensorError::ShapeMismatch {
                operation: "add",
                ..
            })
        ));
    }
}
