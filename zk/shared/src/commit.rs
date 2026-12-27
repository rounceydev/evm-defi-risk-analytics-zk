use crate::codec::{encode_portfolio, encode_prices};
use crate::error::ZkError;
use crate::types::{PortfolioWitness, PriceWitness};
use tiny_keccak::{Hasher, Keccak};

pub const PORTFOLIO_DOMAIN: &[u8] = b"evm-defi-risk/v1/portfolio";
pub const PRICE_DOMAIN: &[u8] = b"evm-defi-risk/v1/prices";
pub const PROGRAM_LABEL: &[u8] = b"risk-guest-v1";

pub fn keccak256(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Keccak::v256();
    let mut out = [0u8; 32];
    hasher.update(bytes);
    hasher.finalize(&mut out);
    out
}

pub fn program_id() -> [u8; 32] {
    keccak256(PROGRAM_LABEL)
}

pub fn commit_portfolio(witness: &PortfolioWitness) -> Result<[u8; 32], ZkError> {
    let encoded = encode_portfolio(witness)?;
    let mut buf = alloc::vec::Vec::with_capacity(PORTFOLIO_DOMAIN.len() + encoded.len());
    buf.extend_from_slice(PORTFOLIO_DOMAIN);
    buf.extend_from_slice(&encoded);
    Ok(keccak256(&buf))
}

pub fn commit_prices(witness: &PriceWitness) -> Result<[u8; 32], ZkError> {
    let encoded = encode_prices(witness)?;
    let mut buf = alloc::vec::Vec::with_capacity(PRICE_DOMAIN.len() + encoded.len());
    buf.extend_from_slice(PRICE_DOMAIN);
    buf.extend_from_slice(&encoded);
    Ok(keccak256(&buf))
}
