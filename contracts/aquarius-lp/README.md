# Aquarius liquidity strategy

A DeFindex strategy that takes one asset (XLM or a stablecoin) and provides liquidity to one Aquarius
pool, constant product or stable. The pool's trading fees grow the value of the position, and that
value is reported in the deposited asset.

Docs: [`docs/strategies/aquarius-lp/`](../../docs/strategies/aquarius-lp/). Testnet deployment and
scenario: [`demo/aquarius-lp/`](../../demo/aquarius-lp/). User exits go through
[`contracts/exit-cooldown`](../exit-cooldown).

## Interface

| Function | Who | What |
|---|---|---|
| `deposit`, `withdraw`, `balance`, `asset` | vault | The DeFindex strategy trait. `balance` needs a live price while liquidity is held and fails without one. `withdraw` pays only the vault or the exit contract. |
| `invest(amount)` | keeper | Swaps to the pool ratio and provides liquidity |
| `divest(lp)` | keeper | Redeems LP shares to idle |
| `harvest(from, data)` | keeper | Books fees; with `data` (minimum output, `i128` as 16 big-endian bytes) claims and sells pool rewards |
| `set_vault`, `set_keeper`, `set_risk`, `set_paused`, `propose_admin`, `accept_admin` | admin | See the architecture doc, section 6 |
| `emergency_unwind(min_out)` | admin | Leaves the pool while the feed is dead, and only then |
| `report`, `position`, `config`, `risk`, `roles`, `reward_route`, `is_allowed`, `extend_ttl` | anyone | Views, and keeping the contract alive |

Constructor: `asset`, then `init_args` in order: admin, keeper, exit contract, pool, oracle, reward
route (optional), risk limits. `testnet/aquarius-lp/setup.sh` shows the encoding.

## Tests

```bash
cargo test -p aquarius_lp_strategy -p exit_cooldown
```

They run against Aquarius's compiled router and pools and the DeFindex vault's compiled wasm, from
`external-contracts/`. Aquarius's files are its protocol 25 release, the newest this SDK's test host
can run; the testnet scenario runs on the version Aquarius has live. The price feed is a mock in
tests and Reflector on testnet.

Not audited.
