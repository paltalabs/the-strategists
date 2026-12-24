import { formatBps, formatUnits } from '../format';
import { AddressLink, Card, Row } from '../ui';
import type { Market } from './config';
import type { LpStrategyState } from './data';

export function LpStrategyCard(props: { market: Market; strategy: LpStrategyState | null; error: string | null }) {
  const { market, strategy: s } = props;
  return (
    <Card title="Strategy · Aquarius liquidity" error={props.error} aside={<AddressLink address={market.strategy} />}>
      {!s ? (
        <p className="muted">{props.error ? 'No data yet; retrying on the next refresh.' : 'Loading…'}</p>
      ) : (
        <Body market={market} s={s} />
      )}
    </Card>
  );
}

function Body({ market, s }: { market: Market; s: LpStrategyState }) {
  const d = s.asset.decimals;
  const sym = s.asset.symbol === 'native' ? 'XLM' : s.asset.symbol;
  const pairSym = s.pair.symbol === 'native' ? 'XLM' : s.pair.symbol;
  const share = s.poolShares > 0n ? (s.books.lp * 10_000n) / s.poolShares : 0n;
  return (
    <>
      <div className="stats">
        <div className="stat">
          <span className="stat-label">Strategy value</span>
          <span className="stat-value">
            {formatUnits(s.books.nav, d)} <small>{sym}</small>
          </span>
        </div>
        <div className="stat">
          <span className="stat-label">Trading fees earned</span>
          <span className="stat-value">
            {formatUnits(s.books.fees, d, 4)} <small>{sym}</small>
          </span>
        </div>
      </div>
      <Row label="Principal" hint="Deposits minus withdrawals, tracked by the contract">
        {formatUnits(s.principal, d)} {sym}
      </Row>
      <Row label="Idle" hint="Waiting for the keeper to provide it as liquidity">
        {formatUnits(s.books.idle, d)} {sym}
      </Row>
      <Row label="Liquidity" hint="Valued from the pool invariant and the oracle price, before exit costs">
        {formatUnits(s.books.lp_value, d)} {sym}
      </Row>
      <Row label="Rewards sold" hint="AQUA emissions, always counted apart from trading fees">
        {formatUnits(s.books.emissions, d, 4)} {sym}
      </Row>
      <h3>Pool</h3>
      <Row label={s.poolType === 'stable' ? 'Stable pool' : 'Constant-product pool'}>
        <AddressLink address={market.pool} />
      </Row>
      <Row label="Reserves">
        {formatUnits(s.reserves[0], d, 0)} {sym} · {formatUnits(s.reserves[1], d, 0)} {pairSym}
      </Row>
      <Row label="Swap fee / our share">
        {formatBps(BigInt(s.poolFeeBps))} / {formatBps(share)}
      </Row>
      <h3>Limits</h3>
      <Row label="Max slippage" hint="Per trade, and for all keeper trades of one day together">{formatBps(BigInt(s.risk.max_slippage_bps))}</Row>
      <Row label="Max gap between pool and oracle">{formatBps(BigInt(s.risk.max_deviation_bps))}</Row>
      <Row label="Exit cost held back" hint="Deducted from the liquidity's value">{formatBps(BigInt(s.risk.exit_cost_bps))}</Row>
      <Row label="Max in the pool">
        {formatUnits(s.risk.max_invested, d, 0)} {sym}, {formatBps(BigInt(s.risk.max_pool_share_bps))} of the pool
      </Row>
      <Row label="Deposits">{s.paused ? 'paused' : 'open'}</Row>
    </>
  );
}
