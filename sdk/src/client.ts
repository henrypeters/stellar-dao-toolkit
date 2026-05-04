import {
  Contract,
  Networks,
  rpc,
  TransactionBuilder,
  BASE_FEE,
  nativeToScVal,
  scValToNative,
  Address,
  xdr,
} from '@stellar/stellar-sdk';
import type {
  DaoClientConfig,
  CreateProposalParams,
  Proposal,
  VoteParams,
} from './types';

const DEFAULT_NETWORK = Networks.TESTNET;
const DEFAULT_RPC = 'https://soroban-testnet.stellar.org';

export class DaoClient {
  private server: rpc.Server;
  private contract: Contract;
  private networkPassphrase: string;

  constructor(config: DaoClientConfig) {
    this.server = new rpc.Server(config.rpcUrl ?? DEFAULT_RPC);
    this.contract = new Contract(config.contractId);
    this.networkPassphrase = config.networkPassphrase ?? DEFAULT_NETWORK;
  }

  /**
   * Create a new governance proposal.
   * Returns the new proposal ID.
   */
  async createProposal(params: CreateProposalParams): Promise<number> {
    const op = this.contract.call(
      'create_proposal',
      new Address(params.proposer).toScVal(),
      nativeToScVal(params.title, { type: 'string' }),
      nativeToScVal(params.description, { type: 'string' }),
    );

    const result = await this._simulateAndSend(params.proposer, op);
    return scValToNative(result.returnValue) as number;
  }

  /**
   * Vote on a proposal.
   */
  async vote(params: VoteParams): Promise<void> {
    const op = this.contract.call(
      'vote',
      new Address(params.voter).toScVal(),
      nativeToScVal(params.proposalId, { type: 'u32' }),
      nativeToScVal(params.support, { type: 'bool' }),
      nativeToScVal(params.weight, { type: 'i128' }),
    );
    await this._simulateAndSend(params.voter, op);
  }

  /**
   * Get a proposal by ID.
   */
  async getProposal(proposalId: number): Promise<Proposal> {
    const op = this.contract.call(
      'get_proposal',
      nativeToScVal(proposalId, { type: 'u32' }),
    );
    const result = await this.server.simulateTransaction(
      await this._buildTx('GAAZI4TCR3TY5OJHCTJC2A4QSY6CJWJH5IAJTGKIN2ER7LBNVKOCCWN', op),
    );
    if (rpc.Api.isSimulationError(result)) {
      throw new Error(`Simulation failed: ${result.error}`);
    }
    const raw = scValToNative((result as rpc.Api.SimulateTransactionSuccessResponse).result!.retval);
    return this._parseProposal(raw);
  }

  /**
   * Get total number of proposals.
   */
  async proposalCount(): Promise<number> {
    const op = this.contract.call('proposal_count');
    const result = await this.server.simulateTransaction(
      await this._buildTx('GAAZI4TCR3TY5OJHCTJC2A4QSY6CJWJH5IAJTGKIN2ER7LBNVKOCCWN', op),
    );
    if (rpc.Api.isSimulationError(result)) {
      throw new Error(`Simulation failed: ${result.error}`);
    }
    return scValToNative((result as rpc.Api.SimulateTransactionSuccessResponse).result!.retval) as number;
  }

  // TODO: implement finalize(proposalId)
  // TODO: implement execute(caller, proposalId)
  // TODO: implement listProposals() — requires pagination support in contract
  // TODO: implement delegate(from, to) — vote delegation not yet in contract

  private async _buildTx(sourceAccount: string, op: xdr.Operation) {
    const account = await this.server.getAccount(sourceAccount);
    return new TransactionBuilder(account, {
      fee: BASE_FEE,
      networkPassphrase: this.networkPassphrase,
    })
      .addOperation(op)
      .setTimeout(30)
      .build();
  }

  private async _simulateAndSend(source: string, op: xdr.Operation) {
    const tx = await this._buildTx(source, op);
    const sim = await this.server.simulateTransaction(tx);
    if (rpc.Api.isSimulationError(sim)) {
      throw new Error(`Simulation failed: ${sim.error}`);
    }
    const assembled = rpc.assembleTransaction(tx, sim).build();
    const sent = await this.server.sendTransaction(assembled);
    if (sent.status === 'ERROR') {
      throw new Error(`Transaction failed: ${JSON.stringify(sent.errorResult)}`);
    }
    // poll for result
    let response = await this.server.getTransaction(sent.hash);
    while (response.status === 'NOT_FOUND') {
      await new Promise((r) => setTimeout(r, 1000));
      response = await this.server.getTransaction(sent.hash);
    }
    if (response.status !== 'SUCCESS') {
      throw new Error(`Transaction failed with status: ${response.status}`);
    }
    return response;
  }

  private _parseProposal(raw: Record<string, unknown>): Proposal {
    return {
      id: raw.id as number,
      proposer: raw.proposer as string,
      title: raw.title as string,
      description: raw.description as string,
      yesVotes: BigInt(raw.yes_votes as string),
      noVotes: BigInt(raw.no_votes as string),
      endLedger: raw.end_ledger as number,
      status: raw.status as Proposal['status'],
      executed: raw.executed as boolean,
    };
  }
}
