#![no_main]
sp1_zkvm::entrypoint!(main);

use zk_shared::{
    decode_portfolio, decode_prices, encode_public_outputs_abi, evaluate_statement, PolicyParams,
};

pub fn main() {
    let portfolio_bytes = sp1_zkvm::io::read_vec();
    let price_bytes = sp1_zkvm::io::read_vec();
    let policy = sp1_zkvm::io::read::<PolicySerde>();

    let portfolio = decode_portfolio(&portfolio_bytes).expect("portfolio");
    let prices = decode_prices(&price_bytes).expect("prices");
    let result = evaluate_statement(&portfolio, &prices, &policy.into_params()).expect("statement");
    sp1_zkvm::io::commit_slice(&encode_public_outputs_abi(&result.outputs));
}

#[derive(serde::Serialize, serde::Deserialize)]
struct PolicySerde {
    chain_id: u64,
    snapshot_block_number: u64,
    snapshot_block_hash: [u8; 32],
    portfolio_commitment: [u8; 32],
    price_commitment: [u8; 32],
    policy_id: [u8; 32],
    risk_model_version: u32,
    authenticity_mode: u8,
    min_health_factor: [u8; 32],
    max_ltv: [u8; 32],
    valid_until: u64,
}

impl PolicySerde {
    fn into_params(self) -> PolicyParams {
        PolicyParams {
            chain_id: self.chain_id,
            snapshot_block_number: self.snapshot_block_number,
            snapshot_block_hash: self.snapshot_block_hash,
            portfolio_commitment: self.portfolio_commitment,
            price_commitment: self.price_commitment,
            policy_id: self.policy_id,
            risk_model_version: self.risk_model_version,
            authenticity_mode: self.authenticity_mode,
            min_health_factor: self.min_health_factor,
            max_ltv: self.max_ltv,
            valid_until: self.valid_until,
        }
    }
}
