export type ProposalStatus = 'Active' | 'Passed' | 'Rejected' | 'Executed';

export interface Proposal {
  id: number;
  proposer: string;
  title: string;
  description: string;
  yesVotes: bigint;
  noVotes: bigint;
  endLedger: number;
  status: ProposalStatus;
  executed: boolean;
}

export interface DaoClientConfig {
  rpcUrl: string;
  contractId: string;
  networkPassphrase?: string;
}

export interface CreateProposalParams {
  proposer: string;
  title: string;
  description: string;
}

export interface VoteParams {
  voter: string;
  proposalId: number;
  support: boolean;
  weight: bigint;
}

// TODO: add TreasuryClientConfig and TreasuryDepositParams types
// TODO: add DelegateVoteParams for vote delegation feature
