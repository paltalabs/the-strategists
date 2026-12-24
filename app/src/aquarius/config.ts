// Addresses of the Aquarius LP strategy, from ../testnet.aquarius-lp.json (repo root).
import type { VaultContracts } from '../config';

export interface Market extends VaultContracts {
  id: 'xlm' | 'usdc';
  label: string;
  /** The other token of the pool. */
  pair: string;
  pool: string;
  /** Exit cooldown contract. */
  gate: string;
}

const matches = import.meta.glob<Record<string, string>>('../../../testnet.aquarius-lp.json', {
  eager: true,
  import: 'default',
});

function market(raw: Record<string, string>, id: Market['id'], label: string, asset: string, pair: string): Market | null {
  const m = {
    id,
    label,
    usdc: raw[asset],
    pair: raw[pair],
    pool: raw[`${id}_pool`],
    gate: raw[`${id}_gate`],
    strategy: raw[`${id}_strategy`],
    vault: raw[`${id}_vault`],
    partner: raw.partner,
    defindex_receiver: raw.defindex_receiver,
  };
  return Object.values(m).every(Boolean) ? m : null;
}

const raw = Object.values(matches)[0] ?? {};

/** The deployed markets. Empty until the contracts are deployed. */
export const MARKETS: Market[] = [
  market(raw, 'xlm', 'Deposit XLM', 'xlm', 'usdc'),
  market(raw, 'usdc', 'Deposit TUSDC', 'usdc', 'usdt'),
].filter((m): m is Market => m !== null);

export const FAUCET: string | null = raw.faucet ?? null;
