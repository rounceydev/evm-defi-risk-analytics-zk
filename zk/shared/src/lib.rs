#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod abi;
mod codec;
mod commit;
mod error;
mod statement;
mod types;

pub use abi::encode_public_outputs_abi;
pub use codec::{decode_portfolio, decode_prices, encode_portfolio, encode_prices};
pub use commit::{
    commit_portfolio, commit_prices, keccak256, program_id, PORTFOLIO_DOMAIN, PRICE_DOMAIN,
};
pub use error::ZkError;
pub use statement::{evaluate_statement, StatementResult};
pub use types::{
    PolicyParams, PortfolioWitness, PositionWitness, PriceEntry, PriceWitness, PublicOutputs,
    MAX_POSITIONS, RISK_MODEL_V1,
};
