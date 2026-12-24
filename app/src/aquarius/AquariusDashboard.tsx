import { useCallback, useEffect, useRef, useState } from 'react';
import { REFRESH_MS } from '../config';
import { loadVault, type VaultState } from '../data';
import { errorMessage } from '../format';
import { Card } from '../ui';
import { VaultCard } from '../VaultCard';
import { MARKETS, type Market } from './config';
import { loadLpPosition, loadLpStrategy, type LpPosition, type LpStrategyState } from './data';
import { LpPositionCard } from './LpPositionCard';
import { LpStrategyCard } from './LpStrategyCard';

interface Loaded<T> {
  data: T | null;
  error: string | null;
}

/** Reads `load` now, after `REFRESH_MS`, and whenever `reload` is called. */
function useLive<T>(load: (() => Promise<T>) | null): Loaded<T> & { reload: () => void } {
  const [state, setState] = useState<Loaded<T>>({ data: null, error: null });
  const [round, setRound] = useState(0);
  const lastLoad = useRef(load);
  useEffect(() => {
    let live = true;
    let timer: number | undefined;
    if (lastLoad.current !== load) {
      lastLoad.current = load;
      setState({ data: null, error: null });
    }
    if (!load) return;
    load()
      .then(
        (data) => live && setState({ data, error: null }),
        (err: unknown) => live && setState((prev) => ({ data: prev.data, error: errorMessage(err) })),
      )
      .finally(() => {
        if (live) timer = window.setTimeout(() => setRound((n) => n + 1), REFRESH_MS);
      });
    return () => {
      live = false;
      window.clearTimeout(timer);
    };
  }, [load, round]);
  const reload = useCallback(() => setRound((n) => n + 1), []);
  return { ...state, reload };
}

function MarketView(props: { market: Market; address: string | null }) {
  const { market, address } = props;
  const loadV = useCallback(() => loadVault(market), [market]);
  const loadS = useCallback(() => loadLpStrategy(market), [market]);
  const loadP = useCallback(() => loadLpPosition(market, address!), [market, address]);
  const vault = useLive<VaultState>(loadV);
  const strategy = useLive<LpStrategyState>(loadS);
  const position = useLive<LpPosition>(address ? loadP : null);
  const onTxDone = useCallback(() => {
    vault.reload();
    strategy.reload();
    position.reload();
  }, [vault.reload, strategy.reload, position.reload]);

  return (
    <div className="grid">
      <VaultCard contracts={market} vault={vault.data} error={vault.error} />
      <LpStrategyCard market={market} strategy={strategy.data} error={strategy.error} />
      <LpPositionCard
        market={market}
        address={address}
        vault={vault.data}
        position={position.data}
        cooldown={strategy.data?.cooldown ?? null}
        error={position.error}
        onTxDone={onTxDone}
      />
      <Card title="How it works">
        <ol className="steps">
          <li>You deposit one asset into a DeFindex vault.</li>
          <li>The vault moves it to the strategy, and the keeper swaps part of it and provides both tokens to one Aquarius pool.</li>
          <li>Every swap in the pool pays a fee. The strategy counts those fees apart from price moves and from AQUA rewards.</li>
          <li>To leave, request an exit and claim it once the cooldown has passed.</li>
        </ol>
        <p className="muted small">
          Providing liquidity can lose money: when the two tokens' prices move apart, the position ends up worth less than holding them.
        </p>
      </Card>
    </div>
  );
}

export function AquariusDashboard(props: { address: string | null }) {
  const [id, setId] = useState<Market['id']>(MARKETS[0]?.id ?? 'xlm');
  const market = MARKETS.find((m) => m.id === id);
  if (!market) {
    return (
      <Card title="Not deployed yet">
        <p>The Aquarius strategy is not deployed on testnet yet.</p>
      </Card>
    );
  }
  return (
    <>
      <nav className="tabs" role="tablist" aria-label="Deposit asset">
        {MARKETS.map((m) => (
          <button key={m.id} role="tab" aria-selected={id === m.id} className={id === m.id ? 'on' : ''} onClick={() => setId(m.id)}>
            {m.label}
          </button>
        ))}
      </nav>
      <MarketView key={market.id} market={market} address={props.address} />
    </>
  );
}
