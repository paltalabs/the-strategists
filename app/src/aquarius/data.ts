// Loaders for the Aquarius LP view. Field names mirror the contracts' #[contracttype] structs.
import { accountExists, simulate } from '../chain';
import { loadToken, type TokenInfo } from '../data';
import type { Market } from './config';

interface Books {
  idle: bigint;
  lp: bigint;
  lp_value: bigint;
  nav: bigint;
  fees: bigint;
  emissions: bigint;
  total_shares: bigint;
}

interface Risk {
  max_invested: bigint;
  max_pool_share_bps: number;
  max_slippage_bps: number;
  max_deviation_bps: number;
  exit_cost_bps: number;
}

export interface LpStrategyState {
  asset: TokenInfo;
  pair: TokenInfo;
  books: Books;
  principal: bigint;
  risk: Risk;
  paused: boolean;
  /** Pool reserves as [asset, pair]. */
  reserves: [bigint, bigint];
  poolFeeBps: number;
  poolType: string;
  poolShares: bigint;
  cooldown: bigint;
}

export interface ExitRequest {
  shares: bigint;
  unlock_at: bigint;
}

export interface LpPosition {
  accountExists: boolean;
  wallet: bigint;
  shares: bigint;
  request: ExitRequest | null;
}

export async function loadLpStrategy(m: Market): Promise<LpStrategyState> {
  const [asset, pair, books, position, risk, roles, tokens, reserves, poolFeeBps, poolType, poolShares, cooldown] = await Promise.all([
    loadToken(m.usdc),
    loadToken(m.pair),
    simulate<Books>(m.strategy, 'report'),
    simulate<{ principal: bigint }>(m.strategy, 'position', { vault: m.vault }),
    simulate<Risk>(m.strategy, 'risk'),
    simulate<{ paused: boolean }>(m.strategy, 'roles'),
    simulate<string[]>(m.pool, 'get_tokens'),
    simulate<bigint[]>(m.pool, 'get_reserves'),
    simulate<number>(m.pool, 'get_fee_fraction'),
    simulate<string>(m.pool, 'pool_type'),
    simulate<bigint>(m.pool, 'get_total_shares'),
    simulate<bigint>(m.gate, 'cooldown'),
  ]);
  const i = tokens.indexOf(m.usdc);
  return {
    asset,
    pair,
    books,
    principal: position.principal,
    risk,
    paused: roles.paused,
    reserves: [reserves[i], reserves[1 - i]],
    poolFeeBps,
    poolType,
    poolShares,
    cooldown,
  };
}

export async function loadLpPosition(m: Market, account: string): Promise<LpPosition> {
  const exists = await accountExists(account);
  const [wallet, shares, request] = await Promise.all([
    exists ? simulate<bigint>(m.usdc, 'balance', { id: account }) : Promise.resolve(0n),
    simulate<bigint>(m.vault, 'balance', { id: account }),
    simulate<ExitRequest | null | undefined>(m.gate, 'get_request', { vault: m.vault, user: account }),
  ]);
  return { accountExists: exists, wallet, shares, request: request ?? null };
}
