#!/usr/bin/env node
import { Command } from 'commander';
import { DaoClient } from 'stellar-dao-sdk';

const program = new Command();

program
  .name('stellar-dao')
  .description('CLI for Stellar DAO Toolkit')
  .version('0.1.0');

// ── Global options ────────────────────────────────────────────────────────────

program
  .option('--rpc <url>', 'Soroban RPC URL', 'https://soroban-testnet.stellar.org')
  .option('--contract <id>', 'Governance contract ID');

function getClient(opts: { rpc: string; contract: string }): DaoClient {
  if (!opts.contract) {
    console.error('Error: --contract is required');
    process.exit(1);
  }
  return new DaoClient({ rpcUrl: opts.rpc, contractId: opts.contract });
}

// ── proposal commands ─────────────────────────────────────────────────────────

const proposal = program.command('proposal').description('Manage proposals');

proposal
  .command('create')
  .description('Create a new proposal')
  .requiredOption('--proposer <address>', 'Proposer Stellar address')
  .requiredOption('--title <title>', 'Proposal title')
  .requiredOption('--description <desc>', 'Proposal description')
  .action(async (opts) => {
    const globals = program.opts();
    const client = getClient(globals as { rpc: string; contract: string });
    const id = await client.createProposal({
      proposer: opts.proposer,
      title: opts.title,
      description: opts.description,
    });
    console.log(`✓ Proposal created with ID: ${id}`);
  });

proposal
  .command('vote')
  .description('Vote on a proposal')
  .requiredOption('--voter <address>', 'Voter Stellar address')
  .requiredOption('--id <number>', 'Proposal ID', parseInt)
  .requiredOption('--support <yes|no>', 'Vote direction')
  .requiredOption('--weight <number>', 'Token weight', BigInt)
  .action(async (opts) => {
    const globals = program.opts();
    const client = getClient(globals as { rpc: string; contract: string });
    await client.vote({
      voter: opts.voter,
      proposalId: opts.id,
      support: opts.support === 'yes',
      weight: opts.weight,
    });
    console.log(`✓ Vote cast on proposal ${opts.id}`);
  });

proposal
  .command('get')
  .description('Get a proposal by ID')
  .requiredOption('--id <number>', 'Proposal ID', parseInt)
  .action(async (opts) => {
    const globals = program.opts();
    const client = getClient(globals as { rpc: string; contract: string });
    const p = await client.getProposal(opts.id);
    console.log(JSON.stringify(p, null, 2));
  });

proposal
  .command('count')
  .description('Get total proposal count')
  .action(async () => {
    const globals = program.opts();
    const client = getClient(globals as { rpc: string; contract: string });
    const count = await client.proposalCount();
    console.log(`Total proposals: ${count}`);
  });

// TODO: proposal list command (requires pagination in contract)
// TODO: proposal finalize command
// TODO: proposal execute command
// TODO: treasury commands (deposit, withdraw, balance)
// TODO: delegate command for vote delegation

program.parse(process.argv);
