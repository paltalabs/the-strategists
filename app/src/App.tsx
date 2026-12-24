import { useCallback, useEffect, useRef, useState, type Dispatch, type SetStateAction } from 'react';
import { CONTRACTS, CONTRACTS_PROBLEM, REFRESH_MS, type Contracts } from './config';
import {
  loadPosition,
  loadStrategy,
  loadVault,
  type Position,
  type StrategyState,
  type VaultState,
} from './data';
import { errorMessage, shortAddress } from './format';
import { AdminPanel } from './AdminPanel';
import { AquariusDashboard } from './aquarius/AquariusDashboard';
import { FaucetCard } from './FaucetCard';
import { PositionCard } from './PositionCard';
import { StrategyCard } from './StrategyCard';
import { VaultCard } from './VaultCard';
import { connectWallet, disconnectWallet } from './wallet';

type StrategyId = 'rwa' | 'aquarius';

const STRATEGIES: ReadonlyArray<{ id: StrategyId; label: string; about: string }> = [
  { id: 'rwa', label: 'RWA Yield-Sharing', about: 'A vault on Stellar that earns from one tokenized real-world-asset strategy.' },
  { id: 'aquarius', label: 'Aquarius Liquidity', about: 'Vaults on Stellar that earn swap fees by providing liquidity on Aquarius.' },
];

/** The strategy lives in the URL (`#aquarius`), so a link can open it directly. */
function strategyFromHash(): StrategyId {
  return window.location.hash === '#aquarius' ? 'aquarius' : 'rwa';
}

function Header(props: { strategy: StrategyId; address: string | null; onConnect: () => void; onDisconnect: () => void }) {
  const current = STRATEGIES.find((s) => s.id === props.strategy)!;
  return (
    <header className="top">
      <div>
        <h1>The Strategists · {current.label} (Testnet)</h1>
        <p className="muted">{current.about}</p>
      </div>
      <div className="top-actions">
        <span className="badge badge-net">Testnet</span>
        {props.address ? (
          <button className="btn btn-ghost" onClick={props.onDisconnect} title={props.address}>
            {shortAddress(props.address)} · Disconnect
          </button>
        ) : (
          <button className="btn" onClick={props.onConnect}>
            Connect wallet
          </button>
        )}
      </div>
    </header>
  );
}

function NotDeployed() {
  return (
    <section className="card">
      <h2>Not deployed yet</h2>
      <p>The testnet contracts are not deployed yet, so there is nothing to show.</p>
      <p className="muted small">{CONTRACTS_PROBLEM}</p>
    </section>
  );
}

interface CardState<T> {
  data: T | null;
  error: string | null;
}

const EMPTY_CARD = { data: null, error: null };

/** Runs `load` and stores its result, or its error next to the last good value. */
async function loadInto<T>(load: () => Promise<T>, set: Dispatch<SetStateAction<CardState<T>>>): Promise<void> {
  try {
    const data = await load();
    set({ data, error: null });
  } catch (err) {
    set((prev) => ({ data: prev.data, error: errorMessage(err) }));
  }
}

type Tab = 'user' | 'admin';

const TABS: ReadonlyArray<{ id: Tab; label: string }> = [
  { id: 'user', label: 'User' },
  { id: 'admin', label: 'Admin' },
];

function Dashboard(props: { contracts: Contracts; address: string | null }) {
  const { contracts, address } = props;
  const [vault, setVault] = useState<CardState<VaultState>>(EMPTY_CARD);
  const [strategy, setStrategy] = useState<CardState<StrategyState>>(EMPTY_CARD);
  const [position, setPosition] = useState<CardState<Position>>(EMPTY_CARD);
  const [updatedAt, setUpdatedAt] = useState<Date | null>(null);
  const [tab, setTab] = useState<Tab>('user');
  const inFlight = useRef<{ address: string | null; promise: Promise<void> } | null>(null);
  const addressRef = useRef(address);
  addressRef.current = address;

  const refresh = useCallback((): Promise<void> => {
    // One refresh at a time. A testnet read can take several seconds, so a fixed interval
    // used to start new rounds before the last one finished and the RPC queue only grew.
    if (inFlight.current && inFlight.current.address === address) return inFlight.current.promise;
    const forAddress = address;
    // Guards against a slow read for a previous wallet landing after a switch.
    const setPositionIfCurrent: Dispatch<SetStateAction<CardState<Position>>> = (v) => {
      if (addressRef.current === forAddress) setPosition(v);
    };
    // Each card renders as soon as its own reads finish.
    const round = Promise.all([
      loadInto(() => loadVault(contracts), setVault),
      loadInto(() => loadStrategy(contracts), setStrategy),
      forAddress ? loadInto(() => loadPosition(contracts, forAddress), setPositionIfCurrent) : Promise.resolve(),
    ]).then(() => setUpdatedAt(new Date()));
    const promise = round.finally(() => {
      if (inFlight.current?.promise === promise) inFlight.current = null;
    });
    inFlight.current = { address: forAddress, promise };
    return promise;
  }, [contracts, address]);

  const onTxDone = useCallback((): void => void refresh(), [refresh]);

  useEffect(() => {
    setPosition(EMPTY_CARD);
    let cancelled = false;
    let timer: number | undefined;
    // The next round is scheduled only after this one settles, never on a fixed clock.
    const tick = async (): Promise<void> => {
      await refresh();
      if (!cancelled) timer = window.setTimeout(() => void tick(), REFRESH_MS);
    };
    void tick();
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [refresh]);

  return (
    <>
      <p className="muted small updated">
        {updatedAt ? `Updated ${updatedAt.toLocaleTimeString()} · refreshes every ${REFRESH_MS / 1000}s` : 'Loading from testnet…'}{' '}
        <button className="link" onClick={() => void refresh()}>
          Refresh now
        </button>
      </p>
      <nav className="tabs" role="tablist">
        {TABS.map((t) => (
          <button key={t.id} role="tab" aria-selected={tab === t.id} className={tab === t.id ? 'on' : ''} onClick={() => setTab(t.id)}>
            {t.label}
          </button>
        ))}
      </nav>
      {tab === 'user' ? (
        <div className="grid">
          <VaultCard contracts={contracts} vault={vault.data} error={vault.error} />
          <StrategyCard contracts={contracts} strategy={strategy.data} error={strategy.error} />
          <PositionCard
            contracts={contracts}
            address={address}
            vault={vault.data}
            position={position.data}
            error={position.error}
            onTxDone={onTxDone}
          />
          <FaucetCard
            contracts={contracts}
            address={address}
            accountExists={position.data?.accountExists ?? null}
            onTxDone={onTxDone}
          />
        </div>
      ) : (
        <AdminPanel
          contracts={contracts}
          address={address}
          vault={vault.data}
          strategy={strategy.data}
          onTxDone={onTxDone}
        />
      )}
    </>
  );
}

export default function App() {
  const [address, setAddress] = useState<string | null>(null);
  const [walletError, setWalletError] = useState<string | null>(null);
  const [strategy, setStrategy] = useState<StrategyId>(strategyFromHash);
  useEffect(() => {
    const onHash = (): void => setStrategy(strategyFromHash());
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);

  async function connect(): Promise<void> {
    setWalletError(null);
    try {
      setAddress(await connectWallet());
    } catch (err) {
      setWalletError(errorMessage(err));
    }
  }

  async function disconnect(): Promise<void> {
    await disconnectWallet().catch(() => undefined);
    setAddress(null);
  }

  return (
    <main className="page">
      <Header strategy={strategy} address={address} onConnect={() => void connect()} onDisconnect={() => void disconnect()} />
      {walletError && <p className="error">{walletError}</p>}
      <nav className="tabs strategies" aria-label="Strategy">
        {STRATEGIES.map((s) => (
          <a key={s.id} href={`#${s.id}`} aria-current={strategy === s.id ? 'page' : undefined} className={strategy === s.id ? 'on' : ''}>
            {s.label}
          </a>
        ))}
      </nav>
      {strategy === 'aquarius' ? (
        <AquariusDashboard address={address} />
      ) : CONTRACTS ? (
        <Dashboard contracts={CONTRACTS} address={address} />
      ) : (
        <NotDeployed />
      )}
      <footer className="muted small">Stellar testnet · test funds only, no real value.</footer>
    </main>
  );
}
