use soroban_sdk::{Bytes, BytesN, Env};

use crate::Error;

pub struct Message {
    pub source_domain: u32,
    pub nonce: BytesN<32>,
    pub hook: Bytes,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Deliver,
    Deposit,
}

pub struct Action {
    pub kind: Kind,
    pub adapter: BytesN<32>,
    pub min_shares: i128,
    pub fee: i128,
}

pub struct Hook {
    pub strkey: Bytes,
    pub action: Option<Action>,
}

pub fn parse_message(
    _env: &Env,
    _message: &Bytes,
    _this: &BytesN<32>,
    _messenger: &BytesN<32>,
) -> Result<Message, Error> {
    todo!()
}

pub fn parse_hook(_env: &Env, _hook: &Bytes) -> Result<Hook, Error> {
    todo!()
}
