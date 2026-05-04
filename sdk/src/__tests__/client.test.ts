import { describe, it, expect } from 'vitest';
import { DaoClient } from '../client';

describe('DaoClient', () => {
  it('should instantiate with config', () => {
    const client = new DaoClient({
      rpcUrl: 'https://soroban-testnet.stellar.org',
      contractId: 'CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4',
    });
    expect(client).toBeDefined();
  });

  // TODO: add integration tests with a deployed contract on testnet
  // TODO: test createProposal returns correct proposal ID
  // TODO: test vote increments yes/no votes correctly
  // TODO: test getProposal returns correct proposal data
  // TODO: test proposalCount increments after creating proposals
});
