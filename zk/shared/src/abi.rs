use crate::types::PublicOutputs;
use alloc::vec::Vec;

/// ABI encoding of `RiskPublicValues`. Every field is a static 32-byte word.
pub fn encode_public_outputs_abi(outputs: &PublicOutputs) -> Vec<u8> {
    let mut out = Vec::with_capacity(18 * 32);
    push_u64(&mut out, outputs.chain_id);
    push_u64(&mut out, outputs.snapshot_block_number);
    out.extend_from_slice(&outputs.snapshot_block_hash);
    out.extend_from_slice(&outputs.portfolio_commitment);
    out.extend_from_slice(&outputs.price_commitment);
    out.extend_from_slice(&outputs.policy_id);
    push_u32(&mut out, outputs.risk_model_version);
    out.extend_from_slice(&outputs.program_id);
    push_u8(&mut out, outputs.authenticity_mode);
    out.extend_from_slice(&outputs.min_health_factor);
    out.extend_from_slice(&outputs.max_ltv);
    out.extend_from_slice(&outputs.health_factor);
    out.extend_from_slice(&outputs.ltv);
    out.extend_from_slice(&outputs.collateral_usd);
    out.extend_from_slice(&outputs.debt_usd);
    out.extend_from_slice(&outputs.liquidation_adjusted_collateral_usd);
    push_u8(&mut out, outputs.threshold_satisfied as u8);
    push_u64(&mut out, outputs.valid_until);
    out
}

fn push_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&[0u8; 24]);
    out.extend_from_slice(&value.to_be_bytes());
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&[0u8; 28]);
    out.extend_from_slice(&value.to_be_bytes());
}

fn push_u8(out: &mut Vec<u8>, value: u8) {
    out.extend_from_slice(&[0u8; 31]);
    out.push(value);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::PublicOutputs;

    #[test]
    fn abi_encoding_is_eighteen_words() {
        let outputs = PublicOutputs {
            chain_id: 31337,
            snapshot_block_number: 10,
            snapshot_block_hash: [1u8; 32],
            portfolio_commitment: [2u8; 32],
            price_commitment: [3u8; 32],
            policy_id: [4u8; 32],
            risk_model_version: 1,
            program_id: [5u8; 32],
            authenticity_mode: 1,
            min_health_factor: [6u8; 32],
            max_ltv: [7u8; 32],
            health_factor: [8u8; 32],
            ltv: [9u8; 32],
            collateral_usd: [10u8; 32],
            debt_usd: [11u8; 32],
            liquidation_adjusted_collateral_usd: [12u8; 32],
            threshold_satisfied: true,
            valid_until: 99,
        };
        let encoded = encode_public_outputs_abi(&outputs);
        assert_eq!(encoded.len(), 576);
        assert_eq!(&encoded[24..32], &31337u64.to_be_bytes());
        assert_eq!(encoded[8 * 32 + 31], 1);
        assert_eq!(encoded[16 * 32 + 31], 1);
    }
}
