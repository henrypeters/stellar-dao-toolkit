#![no_std]

use soroban_sdk::{contract, contractimpl, token, Address, Env};

/// Treasury contract — holds funds on behalf of the DAO.
///
/// TODO: implement withdraw() and spend() functions gated by governance execution.
/// TODO: support multiple token types (currently tracks one token at a time).
/// TODO: emit events on deposit.
#[contract]
pub struct TreasuryContract;

#[contractimpl]
impl TreasuryContract {
    /// Initialize treasury with a governance contract address as the controller.
    pub fn initialize(env: Env, governance: Address) {
        if env.storage().instance().has(&soroban_sdk::symbol_short!("gov")) {
            panic!("already initialized");
        }
        env.storage()
            .instance()
            .set(&soroban_sdk::symbol_short!("gov"), &governance);
    }

    /// Deposit tokens into the treasury.
    pub fn deposit(env: Env, from: Address, token_address: Address, amount: i128) {
        from.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let token_client = token::Client::new(&env, &token_address);
        token_client.transfer(&from, &env.current_contract_address(), &amount);
    }

    /// Get the governance controller address.
    pub fn governance(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&soroban_sdk::symbol_short!("gov"))
            .expect("not initialized")
    }

    // TODO: withdraw(env, to, token_address, amount) — only callable by governance
    // TODO: spend(env, proposal_id, to, token_address, amount) — executes a passed proposal
    // TODO: get_balance(env, token_address) -> i128
}
