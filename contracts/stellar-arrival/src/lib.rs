//! XebraArrival: receives a CCTP V2 transfer on Stellar and acts on it in the same transaction.
#![no_std]

mod parse;

#[cfg(test)]
mod parse_test;
#[cfg(test)]
mod testkit;

use soroban_sdk::contracterror;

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
