//! XebraArrival: receives a CCTP V2 transfer on Stellar and acts on it in the same transaction.
#![no_std]

mod parse;

#[cfg(test)]
mod parse_test;
#[cfg(test)]
mod test;
#[cfg(test)]
mod testkit;

use soroban_sdk::{
    contract, contractclient, contracterror, contractevent, contractimpl, contracttype, Address,
    Bytes, BytesN, Env, Symbol,
};

/// Circle's MessageTransmitter. It refuses any caller but the `destinationCaller` a message names,
/// and calls TokenMessengerMinter, which mints to the message's `mintRecipient`.
#[contractclient(name = "MessageTransmitterClient")]
pub trait MessageTransmitter {
    fn receive_message(env: Env, caller: Address, message: Bytes, attestation: Bytes) -> bool;
}

/// What a hook's adapter must implement: pull `amount` USDC from `from`, put it to work for
/// `beneficiary`, and fail unless the beneficiary gets at least `min_shares`.
#[contractclient(name = "AdapterClient")]
pub trait Adapter {
    fn deposit(
        env: Env,
        from: Address,
        beneficiary: Address,
        amount: i128,
        min_shares: i128,
    ) -> i128;
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    /// May call `rescue`, and nothing else.
    pub admin: Address,
    pub fee_recipient: Address,
    pub usdc: Address,
    pub message_transmitter: Address,
    pub token_messenger_minter: Address,
    /// The largest amount (7-decimal USDC) that is ever handed to an adapter. Above it the
    /// beneficiary gets plain USDC. Zero switches deposits off.
    pub max_action: i128,
}

/// What `arrive` returns, so a submitter can simulate it and see the fee before paying to send it.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    /// `deposited`, `delivered` (no deposit was asked for) or `fallback` (one was, and the
    /// beneficiary got plain USDC instead).
    pub outcome: Symbol,
    /// USDC minted by this message.
    pub amount: i128,
    /// USDC paid to the fee recipient.
    pub fee: i128,
    /// Vault shares reported by the adapter. Zero unless `deposited`.
    pub shares: i128,
}

/// Topics: `arrived`, beneficiary, nonce.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Arrived {
    #[topic]
    pub beneficiary: Address,
    #[topic]
    pub nonce: BytesN<32>,
    pub outcome: Symbol,
    pub amount: i128,
    pub fee: i128,
    pub shares: i128,
    pub source_domain: u32,
    /// The adapter the hook asked for, when it asked for a deposit.
    pub adapter: Option<Address>,
}

/// Topics: `rescued`, token.
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rescued {
    #[topic]
    pub token: Address,
    pub to: Address,
    pub amount: i128,
}

#[contract]
pub struct XebraArrival;

#[contractimpl]
impl XebraArrival {
    pub fn __constructor(
        _env: Env,
        _admin: Address,
        _fee_recipient: Address,
        _usdc: Address,
        _message_transmitter: Address,
        _token_messenger_minter: Address,
        _max_action: i128,
    ) {
        todo!()
    }

    pub fn arrive(_env: Env, _message: Bytes, _attestation: Bytes) -> Result<Receipt, Error> {
        todo!()
    }

    pub fn arrive_plain(_env: Env, _message: Bytes, _attestation: Bytes) -> Result<Receipt, Error> {
        todo!()
    }

    pub fn rescue(_env: Env, _token: Address, _to: Address, _amount: i128) {
        todo!()
    }

    pub fn config(_env: Env) -> Config {
        todo!()
    }
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// The message is shorter than a CCTP V2 burn message.
    BadMessage = 1,
    /// Message or burn body version is not CCTP V2.
    WrongVersion = 2,
    /// The message is not addressed to Circle's TokenMessengerMinter.
    WrongRecipient = 3,
    /// The burn does not mint to this contract.
    WrongMintRecipient = 4,
    /// Another account is named as the only one allowed to complete the message.
    WrongDestinationCaller = 5,
    /// The message is for another chain.
    WrongDestinationDomain = 6,
    /// The hook does not hold a beneficiary address.
    BadHook = 7,
    /// The beneficiary is an address that can never be paid.
    BadBeneficiary = 8,
    /// The beneficiary cannot receive USDC yet (no account or trustline). Nothing was minted:
    /// add the trustline and submit the same message again.
    CannotReceive = 9,
}
