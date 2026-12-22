//! UniLLM model configuration and architecture.

use unillm_core::CoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelConfig {
    pub vocab_size: usize,
    pub hidden_size: usize,
    pub intermediate_size: usize,
    pub num_layers: usize,
    pub num_attention_heads: usize,
    pub num_key_value_heads: usize,
    pub context_length: usize,
    pub tie_embeddings: bool,
}

impl ModelConfig {
    pub fn validate(&self) -> Result<(), CoreError> {
        for (name, value) in [
            ("vocab_size", self.vocab_size),
            ("hidden_size", self.hidden_size),
            ("intermediate_size", self.intermediate_size),
            ("num_layers", self.num_layers),
            ("num_attention_heads", self.num_attention_heads),
            ("num_key_value_heads", self.num_key_value_heads),
            ("context_length", self.context_length),
        ] {
            if value == 0 {
                return Err(CoreError::InvalidDimension {
                    name,
                    value,
                    reason: "must be greater than zero",
                });
            }
        }
        if self.hidden_size % self.num_attention_heads != 0 {
            return Err(CoreError::InvalidDimension {
                name: "hidden_size",
                value: self.hidden_size,
                reason: "must be divisible by num_attention_heads",
            });
        }
        if self.num_key_value_heads > self.num_attention_heads {
            return Err(CoreError::InvalidDimension {
                name: "num_key_value_heads",
                value: self.num_key_value_heads,
                reason: "must not exceed num_attention_heads",
            });
        }
        if self.num_attention_heads % self.num_key_value_heads != 0 {
            return Err(CoreError::InvalidDimension {
                name: "num_attention_heads",
                value: self.num_attention_heads,
                reason: "must be divisible by num_key_value_heads",
            });
        }
        Ok(())
    }

    /// Counts proposed decoder-only Transformer parameters.
    ///
    /// Assumptions: RMSNorm uses one scale per normalized width, biases are absent,
    /// SwiGLU uses gate/up/down matrices, and LM-head weights are tied to token
    /// embeddings when `tie_embeddings` is true.
    pub fn parameter_count(&self) -> Result<usize, CoreError> {
        self.validate()?;
        let h = self.hidden_size;
        let v = self.vocab_size;
        let l = self.num_layers;
        let i = self.intermediate_size;
        let head_dim = h / self.num_attention_heads;

        let embedding = h.checked_mul(v).ok_or(CoreError::ParameterCountOverflow)?;
        let mut count = embedding;
        if !self.tie_embeddings {
            count = count
                .checked_add(embedding)
                .ok_or(CoreError::ParameterCountOverflow)?;
        }

        let attention = h
            .checked_mul(h)
            .and_then(|q| {
                q.checked_add(
                    h.checked_mul(head_dim)?
                        .checked_mul(self.num_key_value_heads)?
                        .checked_mul(2)?,
                )
            })
            .and_then(|x| x.checked_add(h.checked_mul(h)?))
            .ok_or(CoreError::ParameterCountOverflow)?;
        let norms = h.checked_mul(2).ok_or(CoreError::ParameterCountOverflow)?;
        let swiglu = h
            .checked_mul(i)
            .and_then(|x| x.checked_mul(3))
            .ok_or(CoreError::ParameterCountOverflow)?;
        let per_layer = attention
            .checked_add(swiglu)
            .and_then(|x| x.checked_add(norms))
            .ok_or(CoreError::ParameterCountOverflow)?;
        count = count
            .checked_add(
                per_layer
                    .checked_mul(l)
                    .ok_or(CoreError::ParameterCountOverflow)?,
            )
            .ok_or(CoreError::ParameterCountOverflow)?;
        count = count
            .checked_add(h)
            .ok_or(CoreError::ParameterCountOverflow)?;
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proposed() -> ModelConfig {
        ModelConfig {
            vocab_size: 32_000,
            hidden_size: 1_024,
            intermediate_size: 2_500,
            num_layers: 24,
            num_attention_heads: 16,
            num_key_value_heads: 4,
            context_length: 2_048,
            tie_embeddings: true,
        }
    }

    #[test]
    fn rejects_invalid_dimensions() {
        let mut config = proposed();
        config.hidden_size = 1_022;
        assert_eq!(
            config.validate(),
            Err(CoreError::InvalidDimension {
                name: "hidden_size",
                value: 1_022,
                reason: "must be divisible by num_attention_heads",
            })
        );

        let mut config = proposed();
        config.num_key_value_heads = 18;
        assert!(matches!(
            config.validate(),
            Err(CoreError::InvalidDimension {
                name: "num_key_value_heads",
                ..
            })
        ));
    }

    #[test]
    fn computes_documented_parameter_count() {
        let config = proposed();
        assert_eq!(config.parameter_count(), Ok(280_052_736));
    }

    #[test]
    fn untied_embeddings_add_lm_head() {
        let tied = proposed();
        let mut untied = tied;
        untied.tie_embeddings = false;
        assert_eq!(
            untied.parameter_count().unwrap() - tied.parameter_count().unwrap(),
            32_768_000
        );
    }
}
