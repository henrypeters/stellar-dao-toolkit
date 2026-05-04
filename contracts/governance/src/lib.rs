#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, String, Vec,
};

// ── Storage keys ────────────────────────────────────────────────────────────

const PROPOSAL_COUNT: &str = "p_count";
const VOTING_PERIOD: &str = "v_period";
const ADMIN: &str = "admin";

// ── Types ────────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum ProposalStatus {
    Active,
    Passed,
    Rejected,
    Executed,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Proposal {
    pub id: u32,
    pub proposer: Address,
    pub title: String,
    pub description: String,
    pub yes_votes: i128,
    pub no_votes: i128,
    pub end_ledger: u32,
    pub status: ProposalStatus,
    pub executed: bool,
}

#[contracttype]
pub enum DataKey {
    Proposal(u32),
    HasVoted(u32, Address),
}

// ── Contract ─────────────────────────────────────────────────────────────────

#[contract]
pub struct GovernanceContract;

#[contractimpl]
impl GovernanceContract {
    /// Initialize the contract with an admin and voting period (in ledgers).
    pub fn initialize(env: Env, admin: Address, voting_period_ledgers: u32) {
        if env.storage().instance().has(&symbol_short!("admin")) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage()
            .instance()
            .set(&symbol_short!("admin"), &admin);
        env.storage()
            .instance()
            .set(&symbol_short!("vperiod"), &voting_period_ledgers);
        env.storage()
            .instance()
            .set(&symbol_short!("pcount"), &0u32);
    }

    /// Create a new proposal. Any address can propose.
    pub fn create_proposal(
        env: Env,
        proposer: Address,
        title: String,
        description: String,
    ) -> u32 {
        proposer.require_auth();

        let count: u32 = env
            .storage()
            .instance()
            .get(&symbol_short!("pcount"))
            .unwrap_or(0);
        let voting_period: u32 = env
            .storage()
            .instance()
            .get(&symbol_short!("vperiod"))
            .unwrap_or(1000);

        let proposal = Proposal {
            id: count,
            proposer: proposer.clone(),
            title,
            description,
            yes_votes: 0,
            no_votes: 0,
            end_ledger: env.ledger().sequence() + voting_period,
            status: ProposalStatus::Active,
            executed: false,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(count), &proposal);
        env.storage()
            .instance()
            .set(&symbol_short!("pcount"), &(count + 1));

        count
    }

    /// Cast a vote on an active proposal.
    /// weight = number of tokens held (caller must pass this; token verification TODO)
    pub fn vote(env: Env, voter: Address, proposal_id: u32, support: bool, weight: i128) {
        voter.require_auth();

        // TODO: verify voter's token balance on-chain instead of accepting weight param
        if weight <= 0 {
            panic!("weight must be positive");
        }

        let voted_key = DataKey::HasVoted(proposal_id, voter.clone());
        if env.storage().persistent().has(&voted_key) {
            panic!("already voted");
        }

        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .expect("proposal not found");

        if proposal.status != ProposalStatus::Active {
            panic!("proposal not active");
        }
        if env.ledger().sequence() > proposal.end_ledger {
            panic!("voting period ended");
        }

        if support {
            proposal.yes_votes += weight;
        } else {
            proposal.no_votes += weight;
        }

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);
        env.storage().persistent().set(&voted_key, &true);
    }

    /// Finalize a proposal after voting period ends. Sets status to Passed or Rejected.
    pub fn finalize(env: Env, proposal_id: u32) {
        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .expect("proposal not found");

        if proposal.status != ProposalStatus::Active {
            panic!("already finalized");
        }
        if env.ledger().sequence() <= proposal.end_ledger {
            panic!("voting period not ended");
        }

        proposal.status = if proposal.yes_votes > proposal.no_votes {
            ProposalStatus::Passed
        } else {
            ProposalStatus::Rejected
        };

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);
    }

    /// Execute a passed proposal. Admin only.
    /// NOTE: actual cross-contract execution not yet implemented.
    pub fn execute(env: Env, caller: Address, proposal_id: u32) {
        caller.require_auth();
        let admin: Address = env
            .storage()
            .instance()
            .get(&symbol_short!("admin"))
            .expect("not initialized");
        if caller != admin {
            panic!("only admin can execute");
        }

        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .expect("proposal not found");

        if proposal.status != ProposalStatus::Passed {
            panic!("proposal not passed");
        }
        if proposal.executed {
            panic!("already executed");
        }

        // TODO: invoke target contract with encoded calldata
        proposal.executed = true;
        proposal.status = ProposalStatus::Executed;

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);
    }

    /// Get a proposal by ID.
    pub fn get_proposal(env: Env, proposal_id: u32) -> Proposal {
        env.storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .expect("proposal not found")
    }

    /// Get total proposal count.
    pub fn proposal_count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&symbol_short!("pcount"))
            .unwrap_or(0)
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::{Address as _, Ledger}, Env};

    fn setup() -> (Env, GovernanceContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, GovernanceContract);
        let client = GovernanceContractClient::new(&env, &contract_id);
        (env, client)
    }

    #[test]
    fn test_initialize() {
        let (env, client) = setup();
        let admin = Address::generate(&env);
        client.initialize(&admin, &1000);
        assert_eq!(client.proposal_count(), 0);
    }

    #[test]
    fn test_create_proposal() {
        let (env, client) = setup();
        let admin = Address::generate(&env);
        client.initialize(&admin, &1000);

        let proposer = Address::generate(&env);
        let id = client.create_proposal(
            &proposer,
            &String::from_str(&env, "Fund dev grant"),
            &String::from_str(&env, "Allocate 1000 XLM to core dev"),
        );
        assert_eq!(id, 0);
        assert_eq!(client.proposal_count(), 1);
    }

    #[test]
    fn test_vote() {
        let (env, client) = setup();
        let admin = Address::generate(&env);
        client.initialize(&admin, &1000);

        let proposer = Address::generate(&env);
        let id = client.create_proposal(
            &proposer,
            &String::from_str(&env, "Test proposal"),
            &String::from_str(&env, "Description"),
        );

        let voter = Address::generate(&env);
        client.vote(&voter, &id, &true, &500);

        let proposal = client.get_proposal(&id);
        assert_eq!(proposal.yes_votes, 500);
        assert_eq!(proposal.no_votes, 0);
    }

    #[test]
    #[should_panic(expected = "already voted")]
    fn test_double_vote_rejected() {
        let (env, client) = setup();
        let admin = Address::generate(&env);
        client.initialize(&admin, &1000);

        let proposer = Address::generate(&env);
        let id = client.create_proposal(
            &proposer,
            &String::from_str(&env, "Test"),
            &String::from_str(&env, "Desc"),
        );

        let voter = Address::generate(&env);
        client.vote(&voter, &id, &true, &100);
        client.vote(&voter, &id, &true, &100); // should panic
    }

    #[test]
    fn test_finalize_passed() {
        let (env, client) = setup();
        let admin = Address::generate(&env);
        client.initialize(&admin, &10); // short voting period

        let proposer = Address::generate(&env);
        let id = client.create_proposal(
            &proposer,
            &String::from_str(&env, "Test"),
            &String::from_str(&env, "Desc"),
        );

        let voter = Address::generate(&env);
        client.vote(&voter, &id, &true, &100);

        // advance ledger past voting period
        env.ledger().with_mut(|l| l.sequence_number += 20);

        client.finalize(&id);
        let proposal = client.get_proposal(&id);
        assert_eq!(proposal.status, ProposalStatus::Passed);
    }
}
