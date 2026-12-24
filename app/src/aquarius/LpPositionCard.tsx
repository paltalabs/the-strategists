// Deposit into the vault, and leave it in two steps: request, wait for the cooldown, claim.
import { useEffect, useState } from 'react';
import { invoke } from '../chain';
import type { VaultState } from '../data';
import { errorMessage, formatUnits, parseUnits } from '../format';
import { AddressLink, Card, Row, TxNotice, type TxStatus } from '../ui';
import { signerFor } from '../wallet';
import type { Market } from './config';
import type { LpPosition } from './data';

const SHARE_DECIMALS = 7;
/** A claim is refused if it pays over 2% less than the shares are worth now. */
const CLAIM_TOLERANCE_BPS = 200n;
/** How long a request can be claimed once unlocked (exit contract `CLAIM_WINDOW`). */
const CLAIM_WINDOW = 86_400;
/** XLM left in the wallet for the account reserve and fees. */
const XLM_RESERVE = 50_000_000n;

interface Props {
  market: Market;
  address: string | null;
  vault: VaultState | null;
  position: LpPosition | null;
  cooldown: bigint | null;
  error: string | null;
  onTxDone: () => void;
}

function duration(seconds: number): string {
  const h = Math.floor(seconds / 3600);
  if (h > 0) return `${h} h ${Math.floor((seconds % 3600) / 60)} min`;
  const m = Math.floor(seconds / 60);
  return m > 0 ? `${m} min ${seconds % 60} s` : `${seconds} s`;
}

function useNow(): number {
  const [now, setNow] = useState(() => Math.floor(Date.now() / 1000));
  useEffect(() => {
    const t = window.setInterval(() => setNow(Math.floor(Date.now() / 1000)), 1000);
    return () => window.clearInterval(t);
  }, []);
  return now;
}

export function LpPositionCard(props: Props) {
  const { market, address, vault, position } = props;
  const [depositInput, setDepositInput] = useState('');
  const [exitInput, setExitInput] = useState('');
  const [tx, setTx] = useState<TxStatus | null>(null);
  const now = useNow();
  const busy = tx?.kind === 'pending';

  if (!address || !vault || !position) {
    return (
      <Card title="My position" error={address ? props.error : null}>
        <p className="muted">
          {!address ? 'Connect a wallet to see your balance, deposit and leave.' : props.error ? 'No data yet; retrying on the next refresh.' : 'Loading…'}
        </p>
      </Card>
    );
  }

  const native = vault.usdc.symbol === 'native';
  const sym = native ? 'XLM' : vault.usdc.symbol;
  const d = vault.usdc.decimals;
  const spendable = native ? (position.wallet > XLM_RESERVE ? position.wallet - XLM_RESERVE : 0n) : position.wallet;
  const valueOf = (shares: bigint): bigint => (vault.totalSupply > 0n ? (shares * vault.totalManaged) / vault.totalSupply : 0n);
  const request = position.request;
  const remaining = request ? Number(request.unlock_at) - now : 0;
  const expired = remaining < -CLAIM_WINDOW;

  async function run(label: string, contract: string, method: string, args: Record<string, unknown>): Promise<void> {
    setTx({ kind: 'pending', label });
    try {
      const hash = await invoke(contract, method, args, address!, signerFor(address!));
      setTx({ kind: 'ok', label: `${label} confirmed`, hash });
      props.onTxDone();
    } catch (err) {
      setTx({ kind: 'error', label: `${label} failed`, message: errorMessage(err) });
    }
  }
  const refuse = (label: string, message: string): void => setTx({ kind: 'error', label, message });

  function deposit(): void {
    const amount = parseUnits(depositInput, d);
    if (amount === null || amount <= 0n) return refuse('Deposit', 'Enter a positive amount.');
    if (amount > spendable) return refuse('Deposit', `You can deposit up to ${formatUnits(spendable, d)} ${sym}.`);
    void run('Deposit', market.vault, 'deposit', { amounts_desired: [amount], amounts_min: [amount], from: address, invest: false });
  }

  function requestExit(): void {
    const pct = Number(exitInput);
    if (!Number.isFinite(pct) || pct <= 0 || pct > 100) return refuse('Request exit', 'Enter a percentage between 0 and 100.');
    const shares = pct === 100 ? position!.shares : (position!.shares * BigInt(Math.round(pct * 100))) / 10_000n;
    if (shares <= 0n) return refuse('Request exit', 'You hold no vault shares.');
    void run('Request exit', market.gate, 'request', { vault: market.vault, user: address, shares });
  }

  function claim(): void {
    const min = (valueOf(request!.shares) * (10_000n - CLAIM_TOLERANCE_BPS)) / 10_000n;
    void run('Claim', market.gate, 'claim', { vault: market.vault, user: address, min_amount: min });
  }

  return (
    <Card title="My position" error={props.error}>
      {!position.accountExists && (
        <p className="warn">
          This account is not funded on testnet. Get testnet XLM first:{' '}
          <a href={`https://friendbot.stellar.org/?addr=${address}`} target="_blank" rel="noreferrer">
            Friendbot
          </a>
          , then refresh.
        </p>
      )}
      <div className="stats">
        <div className="stat">
          <span className="stat-label">Wallet {sym}</span>
          <span className="stat-value">{formatUnits(position.wallet, d)}</span>
        </div>
        <div className="stat">
          <span className="stat-label">My value</span>
          <span className="stat-value">
            {formatUnits(valueOf(position.shares), d)} <small>{sym}</small>
          </span>
        </div>
      </div>
      <Row label="My vault shares">{formatUnits(position.shares, SHARE_DECIMALS, 4)}</Row>

      <div className="forms">
        <div className="form">
          <h3>Deposit</h3>
          <div className="input-row">
            <input inputMode="decimal" placeholder={`Amount in ${sym}`} value={depositInput} onChange={(e) => setDepositInput(e.target.value)} />
            <button className="btn btn-ghost btn-small" onClick={() => setDepositInput(formatUnits(spendable, d, d).replace(/,/g, ''))}>
              Max
            </button>
          </div>
          <button className="btn" onClick={deposit} disabled={busy || !position.accountExists}>
            Deposit
          </button>
        </div>

        <div className="form">
          <h3>Leave</h3>
          <div className="input-row">
            <input inputMode="decimal" placeholder="Percent of my shares" value={exitInput} onChange={(e) => setExitInput(e.target.value)} />
            <button className="btn btn-ghost btn-small" onClick={() => setExitInput('100')}>
              Max
            </button>
          </div>
          <button className="btn" onClick={requestExit} disabled={busy || position.shares === 0n}>
            Request exit
          </button>
          {request && <p className="muted small">Adding to an open request restarts its wait.</p>}
        </div>
      </div>

      {request && (
        <div className="exit">
          <h3>Exit in progress</h3>
          <Row label="Shares waiting">
            {formatUnits(request.shares, SHARE_DECIMALS, 4)} (≈ {formatUnits(valueOf(request.shares), d)} {sym})
          </Row>
          <Row label="Ready">{remaining > 0 ? `in ${duration(remaining)}` : expired ? 'expired, ask again' : `now, for ${duration(CLAIM_WINDOW + remaining)}`}</Row>
          <div className="input-row">
            {expired ? (
              <button className="btn" onClick={() => void run('Request exit', market.gate, 'request', { vault: market.vault, user: address, shares: 0n })} disabled={busy}>
                Request again
              </button>
            ) : (
              <button className="btn" onClick={claim} disabled={busy || remaining > 0}>
                Claim
              </button>
            )}
            <button className="btn btn-ghost" onClick={() => void run('Cancel exit', market.gate, 'cancel', { vault: market.vault, user: address })} disabled={busy}>
              Cancel
            </button>
          </div>
        </div>
      )}
      <TxNotice status={tx} />
      <p className="muted small">
        Leaving takes two steps: request, then claim{props.cooldown !== null && ` after ${duration(Number(props.cooldown))}`}. The value
        keeps moving with the pool while you wait. Your shares are held by the exit contract <AddressLink address={market.gate} /> and
        you can cancel at any time.
      </p>
    </Card>
  );
}
