use crate::error::ZkError;
use crate::types::{PortfolioWitness, PositionWitness, PriceEntry, PriceWitness, MAX_POSITIONS};
use alloc::vec::Vec;

pub fn encode_portfolio(witness: &PortfolioWitness) -> Result<Vec<u8>, ZkError> {
    validate_positions(&witness.positions)?;
    if witness.version != 1 {
        return Err(ZkError::InvalidEncoding);
    }
    let mut out = Vec::with_capacity(2 + witness.positions.len() * 101 + 32);
    out.push(witness.version);
    out.push(witness.positions.len() as u8);
    for position in &witness.positions {
        out.extend_from_slice(&position.asset_id);
        out.extend_from_slice(&position.collateral_amount);
        out.extend_from_slice(&position.debt_amount);
        out.push(position.decimals);
        out.extend_from_slice(&position.liquidation_threshold_bps.to_be_bytes());
        out.extend_from_slice(&position.ltv_bps.to_be_bytes());
    }
    out.extend_from_slice(&witness.salt);
    Ok(out)
}

pub fn decode_portfolio(bytes: &[u8]) -> Result<PortfolioWitness, ZkError> {
    if bytes.len() < 34 {
        return Err(ZkError::InvalidEncoding);
    }
    let version = bytes[0];
    let count = bytes[1] as usize;
    if count == 0 {
        return Err(ZkError::EmptyPortfolio);
    }
    if count > MAX_POSITIONS {
        return Err(ZkError::PortfolioTooLarge);
    }
    let expected = 2 + count * 101 + 32;
    if bytes.len() != expected {
        return Err(ZkError::InvalidEncoding);
    }
    let mut positions = Vec::with_capacity(count);
    let mut offset = 2;
    for _ in 0..count {
        let mut asset_id = [0u8; 32];
        let mut collateral_amount = [0u8; 32];
        let mut debt_amount = [0u8; 32];
        asset_id.copy_from_slice(&bytes[offset..offset + 32]);
        offset += 32;
        collateral_amount.copy_from_slice(&bytes[offset..offset + 32]);
        offset += 32;
        debt_amount.copy_from_slice(&bytes[offset..offset + 32]);
        offset += 32;
        let decimals = bytes[offset];
        offset += 1;
        let liquidation_threshold_bps = u16::from_be_bytes([bytes[offset], bytes[offset + 1]]);
        offset += 2;
        let ltv_bps = u16::from_be_bytes([bytes[offset], bytes[offset + 1]]);
        offset += 2;
        positions.push(PositionWitness {
            asset_id,
            collateral_amount,
            debt_amount,
            decimals,
            liquidation_threshold_bps,
            ltv_bps,
        });
    }
    let mut salt = [0u8; 32];
    salt.copy_from_slice(&bytes[offset..offset + 32]);
    let witness = PortfolioWitness {
        version,
        positions,
        salt,
    };
    validate_positions(&witness.positions)?;
    Ok(witness)
}

pub fn encode_prices(witness: &PriceWitness) -> Result<Vec<u8>, ZkError> {
    validate_prices(&witness.prices)?;
    if witness.version != 1 {
        return Err(ZkError::InvalidEncoding);
    }
    let mut out = Vec::with_capacity(2 + witness.prices.len() * 72 + 32);
    out.push(witness.version);
    out.push(witness.prices.len() as u8);
    for price in &witness.prices {
        out.extend_from_slice(&price.asset_id);
        out.extend_from_slice(&price.price_usd_1e8);
        out.extend_from_slice(&price.updated_at.to_be_bytes());
    }
    out.extend_from_slice(&witness.salt);
    Ok(out)
}

pub fn decode_prices(bytes: &[u8]) -> Result<PriceWitness, ZkError> {
    if bytes.len() < 34 {
        return Err(ZkError::InvalidEncoding);
    }
    let version = bytes[0];
    let count = bytes[1] as usize;
    if count == 0 || count > MAX_POSITIONS {
        return Err(ZkError::InvalidEncoding);
    }
    let expected = 2 + count * 72 + 32;
    if bytes.len() != expected {
        return Err(ZkError::InvalidEncoding);
    }
    let mut prices = Vec::with_capacity(count);
    let mut offset = 2;
    for _ in 0..count {
        let mut asset_id = [0u8; 32];
        let mut price_usd_1e8 = [0u8; 32];
        asset_id.copy_from_slice(&bytes[offset..offset + 32]);
        offset += 32;
        price_usd_1e8.copy_from_slice(&bytes[offset..offset + 32]);
        offset += 32;
        let mut ts = [0u8; 8];
        ts.copy_from_slice(&bytes[offset..offset + 8]);
        offset += 8;
        prices.push(PriceEntry {
            asset_id,
            price_usd_1e8,
            updated_at: u64::from_be_bytes(ts),
        });
    }
    let mut salt = [0u8; 32];
    salt.copy_from_slice(&bytes[offset..offset + 32]);
    let witness = PriceWitness {
        version,
        prices,
        salt,
    };
    validate_prices(&witness.prices)?;
    Ok(witness)
}

fn validate_positions(positions: &[PositionWitness]) -> Result<(), ZkError> {
    if positions.is_empty() {
        return Err(ZkError::EmptyPortfolio);
    }
    if positions.len() > MAX_POSITIONS {
        return Err(ZkError::PortfolioTooLarge);
    }
    for window in positions.windows(2) {
        if window[0].asset_id == window[1].asset_id {
            return Err(ZkError::DuplicateAsset);
        }
        if window[0].asset_id > window[1].asset_id {
            return Err(ZkError::Unsorted);
        }
    }
    for position in positions {
        if position.decimals > 18 {
            return Err(ZkError::UnsupportedDecimals);
        }
        if position.liquidation_threshold_bps > 10_000 || position.ltv_bps > 10_000 {
            return Err(ZkError::InvalidThreshold);
        }
    }
    Ok(())
}

fn validate_prices(prices: &[PriceEntry]) -> Result<(), ZkError> {
    if prices.is_empty() || prices.len() > MAX_POSITIONS {
        return Err(ZkError::InvalidEncoding);
    }
    for window in prices.windows(2) {
        if window[0].asset_id == window[1].asset_id {
            return Err(ZkError::DuplicateAsset);
        }
        if window[0].asset_id > window[1].asset_id {
            return Err(ZkError::Unsorted);
        }
    }
    Ok(())
}
