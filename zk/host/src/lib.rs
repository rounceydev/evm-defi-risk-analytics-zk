use serde::{Deserialize, Serialize};
use thiserror::Error;
use zk_shared::{
    encode_public_outputs_abi, evaluate_statement, PolicyParams, PortfolioWitness, PriceWitness,
    PublicOutputs,
};

#[derive(Debug, Error)]
pub enum HostError {
    #[error(transparent)]
    Zk(#[from] zk_shared::ZkError),
    #[error("SP1 proving is not available in this build or on this operating system")]
    ProvingUnavailable,
    #[error("mock proofs are rejected")]
    MockProofRejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProveRequest {
    pub portfolio: Vec<u8>,
    pub prices: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeEvaluation {
    pub outputs: PublicOutputsDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicOutputsDto {
    pub health_factor: String,
    pub ltv: String,
    pub collateral_usd: String,
    pub debt_usd: String,
    pub threshold_satisfied: bool,
    pub authenticity_mode: u8,
}

pub fn evaluate_native(
    portfolio: &PortfolioWitness,
    prices: &PriceWitness,
    policy: &PolicyParams,
) -> Result<PublicOutputs, HostError> {
    Ok(evaluate_statement(portfolio, prices, policy)?.outputs)
}

pub fn public_values_abi(
    portfolio: &PortfolioWitness,
    prices: &PriceWitness,
    policy: &PolicyParams,
) -> Result<Vec<u8>, HostError> {
    Ok(encode_public_outputs_abi(&evaluate_native(
        portfolio, prices, policy,
    )?))
}

/// Real proving is performed only by an SP1-enabled Linux/macOS build.
/// This function never returns a fabricated proof.
pub fn prove_unavailable_reason() -> &'static str {
    "SP1 local proving requires the succinct toolchain on Linux or macOS. Mock proofs are not accepted."
}

pub fn reject_mock_proof(proof_bytes: &[u8], mock_flag: bool) -> Result<(), HostError> {
    if mock_flag || proof_bytes.is_empty() {
        return Err(HostError::MockProofRejected);
    }
    Ok(())
}
