use crate::commit::{commit_portfolio, commit_prices, program_id};
use crate::error::ZkError;
use crate::types::{PolicyParams, PortfolioWitness, PriceWitness, PublicOutputs, RISK_MODEL_V1};
use risk_math::{LendingTotals, MathError, PositionInput, Uint256};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementResult {
    pub outputs: PublicOutputs,
    pub totals: LendingTotals,
}

pub fn evaluate_statement(
    portfolio: &PortfolioWitness,
    prices: &PriceWitness,
    policy: &PolicyParams,
) -> Result<StatementResult, ZkError> {
    if policy.risk_model_version != RISK_MODEL_V1 {
        return Err(ZkError::UnsupportedModel(policy.risk_model_version));
    }
    if policy.valid_until == 0 {
        return Err(ZkError::InvalidValidity);
    }
    if policy.authenticity_mode == 0 || policy.authenticity_mode > 2 {
        return Err(ZkError::InvalidEncoding);
    }

    let portfolio_commitment = commit_portfolio(portfolio)?;
    let price_commitment = commit_prices(prices)?;
    if portfolio_commitment != policy.portfolio_commitment
        || price_commitment != policy.price_commitment
    {
        return Err(ZkError::CommitmentMismatch);
    }

    let mut inputs = alloc::vec::Vec::with_capacity(portfolio.positions.len());
    for position in &portfolio.positions {
        let price = prices
            .prices
            .iter()
            .find(|p| p.asset_id == position.asset_id)
            .ok_or(ZkError::MissingPrice)?;
        inputs.push(PositionInput {
            collateral_amount: Uint256::from_be_bytes(position.collateral_amount),
            debt_amount: Uint256::from_be_bytes(position.debt_amount),
            decimals: position.decimals,
            price_usd_1e8: Uint256::from_be_bytes(price.price_usd_1e8),
            liquidation_threshold_bps: position.liquidation_threshold_bps,
            ltv_bps: position.ltv_bps,
        });
    }

    let totals = LendingTotals::from_positions(&inputs).map_err(map_math)?;
    let min_hf = Uint256::from_be_bytes(policy.min_health_factor);
    let max_ltv = Uint256::from_be_bytes(policy.max_ltv);
    let threshold_satisfied = totals.health_factor >= min_hf && totals.ltv <= max_ltv;

    Ok(StatementResult {
        outputs: PublicOutputs {
            chain_id: policy.chain_id,
            snapshot_block_number: policy.snapshot_block_number,
            snapshot_block_hash: policy.snapshot_block_hash,
            portfolio_commitment,
            price_commitment,
            policy_id: policy.policy_id,
            risk_model_version: policy.risk_model_version,
            program_id: program_id(),
            authenticity_mode: policy.authenticity_mode,
            min_health_factor: policy.min_health_factor,
            max_ltv: policy.max_ltv,
            health_factor: totals.health_factor.to_be_bytes(),
            ltv: totals.ltv.to_be_bytes(),
            collateral_usd: totals.collateral_usd.to_be_bytes(),
            debt_usd: totals.debt_usd.to_be_bytes(),
            liquidation_adjusted_collateral_usd: totals
                .liquidation_adjusted_collateral_usd
                .to_be_bytes(),
            threshold_satisfied,
            valid_until: policy.valid_until,
        },
        totals,
    })
}

fn map_math(err: MathError) -> ZkError {
    match err {
        MathError::Overflow => ZkError::Math("overflow"),
        MathError::DivisionByZero => ZkError::Math("division by zero"),
        MathError::UnsupportedDecimals(_) => ZkError::UnsupportedDecimals,
        MathError::ZeroPrice => ZkError::Math("zero price"),
        MathError::InvalidThreshold => ZkError::InvalidThreshold,
        MathError::EmptyInput => ZkError::EmptyPortfolio,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{PositionWitness, PriceEntry};
    use risk_math::HEALTH_FACTOR_SCALE;

    fn asset(id: u8) -> [u8; 32] {
        let mut out = [0u8; 32];
        out[31] = id;
        out
    }

    fn u256_bytes(value: u128) -> [u8; 32] {
        Uint256::from(value).to_be_bytes()
    }

    fn fixture() -> (PortfolioWitness, PriceWitness, PolicyParams) {
        let portfolio = PortfolioWitness {
            version: 1,
            positions: alloc::vec![PositionWitness {
                asset_id: asset(1),
                collateral_amount: u256_bytes(1_000_000_000_000_000_000),
                debt_amount: u256_bytes(500_000_000_000_000_000),
                decimals: 18,
                liquidation_threshold_bps: 8_000,
                ltv_bps: 7_500,
            }],
            salt: [7u8; 32],
        };
        let prices = PriceWitness {
            version: 1,
            prices: alloc::vec![PriceEntry {
                asset_id: asset(1),
                price_usd_1e8: u256_bytes(200_000_000_000),
                updated_at: 1_700_000_000,
            }],
            salt: [9u8; 32],
        };
        let policy = PolicyParams {
            chain_id: 31337,
            snapshot_block_number: 10,
            snapshot_block_hash: [1u8; 32],
            portfolio_commitment: commit_portfolio(&portfolio).unwrap(),
            price_commitment: commit_prices(&prices).unwrap(),
            policy_id: [2u8; 32],
            risk_model_version: 1,
            authenticity_mode: 1,
            min_health_factor: Uint256::from(HEALTH_FACTOR_SCALE).to_be_bytes(),
            max_ltv: Uint256::from(HEALTH_FACTOR_SCALE).to_be_bytes(),
            valid_until: 1_800_000_000,
        };
        (portfolio, prices, policy)
    }

    #[test]
    fn valid_fixture_satisfies_threshold() {
        let (portfolio, prices, policy) = fixture();
        let result = evaluate_statement(&portfolio, &prices, &policy).unwrap();
        assert!(result.outputs.threshold_satisfied);
        assert_eq!(
            Uint256::from_be_bytes(result.outputs.health_factor),
            Uint256::from(1_600_000_000_000_000_000u128)
        );
    }

    #[test]
    fn commitment_mismatch_is_rejected() {
        let (portfolio, prices, mut policy) = fixture();
        policy.portfolio_commitment[0] ^= 1;
        let err = evaluate_statement(&portfolio, &prices, &policy).unwrap_err();
        assert_eq!(err, ZkError::CommitmentMismatch);
    }

    #[test]
    fn encoding_round_trip() {
        let (portfolio, prices, _) = fixture();
        let encoded = crate::encode_portfolio(&portfolio).unwrap();
        assert_eq!(crate::decode_portfolio(&encoded).unwrap(), portfolio);
        let encoded_prices = crate::encode_prices(&prices).unwrap();
        assert_eq!(crate::decode_prices(&encoded_prices).unwrap(), prices);
    }
}
