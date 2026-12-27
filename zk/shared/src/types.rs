pub const MAX_POSITIONS: usize = 32;
pub const RISK_MODEL_V1: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionWitness {
    pub asset_id: [u8; 32],
    pub collateral_amount: [u8; 32],
    pub debt_amount: [u8; 32],
    pub decimals: u8,
    pub liquidation_threshold_bps: u16,
    pub ltv_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioWitness {
    pub version: u8,
    pub positions: alloc::vec::Vec<PositionWitness>,
    pub salt: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceEntry {
    pub asset_id: [u8; 32],
    pub price_usd_1e8: [u8; 32],
    pub updated_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceWitness {
    pub version: u8,
    pub prices: alloc::vec::Vec<PriceEntry>,
    pub salt: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyParams {
    pub chain_id: u64,
    pub snapshot_block_number: u64,
    pub snapshot_block_hash: [u8; 32],
    pub portfolio_commitment: [u8; 32],
    pub price_commitment: [u8; 32],
    pub policy_id: [u8; 32],
    pub risk_model_version: u32,
    pub authenticity_mode: u8,
    pub min_health_factor: [u8; 32],
    pub max_ltv: [u8; 32],
    pub valid_until: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicOutputs {
    pub chain_id: u64,
    pub snapshot_block_number: u64,
    pub snapshot_block_hash: [u8; 32],
    pub portfolio_commitment: [u8; 32],
    pub price_commitment: [u8; 32],
    pub policy_id: [u8; 32],
    pub risk_model_version: u32,
    pub program_id: [u8; 32],
    pub authenticity_mode: u8,
    pub min_health_factor: [u8; 32],
    pub max_ltv: [u8; 32],
    pub health_factor: [u8; 32],
    pub ltv: [u8; 32],
    pub collateral_usd: [u8; 32],
    pub debt_usd: [u8; 32],
    pub liquidation_adjusted_collateral_usd: [u8; 32],
    pub threshold_satisfied: bool,
    pub valid_until: u64,
}
