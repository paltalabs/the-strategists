# Aquarius liquidity strategy: architecture

A DeFindex vault takes one asset from its depositors, XLM or a stablecoin. This strategy turns that
asset into a liquidity position in one Aquarius pool and reports what the position is worth in the
deposited asset. The pool's trading fees make that value grow.

Economics are in [`economic-design.md`](./economic-design.md), risks in
[`threat-model.md`](./threat-model.md). References are `file:line` from the repository root.

## 1. Pieces

| Piece | What it does | Where |
|---|---|---|
| DeFindex vault | Holds depositors' shares, charges the fee on gains, splits it with the partner | existing contract, not in this repo |
| Strategy | Swaps, provides liquidity, values the position, tracks principal and fees | `contracts/aquarius-lp` |
| Exit cooldown | Holds a user's vault shares for the waiting time, then redeems them | `contracts/exit-cooldown` |
| Aquarius pool | Constant-product or stable pool of two tokens; pays the trading fees | external |
| Price feed | SEP-40 contract quoting both tokens in the same base (Reflector) | external |
| Keeper | Decides when idle money goes into the pool and when it comes back | off-chain key |

```
user ──deposit──▶ vault ──invest──▶ strategy ──swap + deposit──▶ Aquarius pool
 ▲                  ▲                  │  ▲
 │                  └─rebalance/rescue─┘  └── price feed (live price or no operation)
 │                                     │
 └──claim── exit cooldown ◀──withdraw──┘
              ▲
              └── request (user hands over vault shares, waits)
```

One strategy instance serves one asset, one pool and one vault. An XLM vault and a stablecoin vault
are two deployments of the same code. The pool, the price feed, the exit contract and the reward
route are chosen in the constructor and never change
(`contracts/aquarius-lp/src/lib.rs:163`): moving to another pool means deploying another instance
and letting the vault rebalance into it. That is what "configurable pool selection" means here, and
it keeps a stolen admin key from pointing deposits at a hostile pool.

The constructor checks its dependencies live and stores nothing if any check fails: the pool type,
that the pool holds the asset, equal decimals of both tokens, a price that can be read now, and
limits inside the hard caps.

Supported pools: `constant_product` and `stable` with two tokens. Concentrated-liquidity pools are
not supported: they need range management, which is a different strategy.

## 2. Deposits

1. The user deposits into the vault. The money waits idle there.
2. The vault manager moves it to the strategy. `deposit` (`contracts/aquarius-lp/src/lib.rs:224`)
   takes exactly that amount and keeps it idle. It makes no trade, so a deposit never reports a loss.
3. The keeper calls `invest` (`contracts/aquarius-lp/src/lib.rs:373`):
   - reads the live price and refuses if the pool's price is too far from it;
   - swaps the part the pool ratio needs. In a constant-product pool that is the closed-form
     single-sided amount (`contracts/aquarius-lp/src/math.rs:51`), slightly under half; in a stable
     pool it follows the current reserves;
   - provides both tokens;
   - compares the value received with the value spent, and refuses if more than
     `max_slippage_bps` was lost;
   - checks the caps on invested value and on the share of the pool.

Only an allowlisted vault can deposit, and only one vault at a time can hold a position
(`contracts/aquarius-lp/src/lib.rs:233`). Entry costs are shared by all strategy shares, so a second
vault could otherwise pass its costs on to the first.

## 3. What the position is worth

`balance` is `idle + liquidity value - exit cost`, computed on every call from live data
(`contracts/aquarius-lp/src/lib.rs:71`).

| Pool | Liquidity value, in the deposited asset |
|---|---|
| Constant product | `2 * sqrt(reserve_a * reserve_b * price) * our_lp / total_lp` |
| Stable | `our_lp * virtual_price * min(1, price)` |

`price` is the pair token's price in the deposited asset, from the feed. The formulas use the pool's
invariant, which a swap can only raise, and only by its fee. The pool's current price is never an
input, so trading in the pool before a deposit or a withdrawal does not move the balance
(`contracts/aquarius-lp/src/pool.rs:61`, test `swapping_in_the_pool_cannot_move_the_balance`).

The exit cost (`exit_cost_bps`, fixed at deployment) is held back because leaving needs a swap. It
is an estimate on the safe side; what an exit does not use stays in the position for whoever
remains.

There is no stored price. If the feed does not answer, answers with zero, or is older than
`max_age`, every operation that needs a price fails (`contracts/aquarius-lp/src/oracle.rs:10`). A
stored value would let whoever can make a read fail trade at an old price. The cost is that a dead
feed stops the vault's deposits and withdrawals until the feed returns or the admin unwinds
(section 6).

## 4. Principal, fees and rewards

The strategy keeps three numbers apart:

- **Principal**: net deposits per vault, `VaultPosition` (`contracts/aquarius-lp/src/storage.rs:102`).
- **Trading fees**: measured from the pool itself. Each LP share stands for a growing amount of the
  pool's invariant; that growth comes only from fees. At every operation the strategy credits the
  growth since the last one, at today's value (`contracts/aquarius-lp/src/lib.rs:84`). Price moves
  and impermanent loss never enter this number.
- **Emissions**: rewards the pool pays in another token, sold by the keeper through a fixed route
  (`contracts/aquarius-lp/src/lib.rs:332`). They have their own counter and are never added to fees.

`report()` returns all of them (`contracts/aquarius-lp/src/lib.rs:547`).

**Distribution.** Fees stay in the pool and raise the value of the position, so the vault's share
price rises and every depositor owns a proportional part. The vault charges its fee on the gain and
splits it between the partner and the infrastructure provider. Everything is paid in the deposited
asset. The vault sees one number, the change in balance, so its fee applies to the whole gain,
including gains from price moves, and only after earlier losses are recovered.

## 5. Leaving, and the cooldown

A user leaves through the exit contract:

1. `request` hands over vault shares and starts the clock (`contracts/exit-cooldown/src/lib.rs:117`).
2. After `cooldown` seconds, `claim` redeems them in the vault and forwards what arrived, or fails if
   it is under the user's minimum (`contracts/exit-cooldown/src/lib.rs:148`).
3. `cancel` returns the shares at any time (`contracts/exit-cooldown/src/lib.rs:137`).

A matured request can be claimed for one day, then has to be made again; otherwise one old request
would be a permanent right to leave at once. The shares keep earning, and losing, while they wait.

The strategy sends money to two addresses only: the vault itself, or the exit contract
(`contracts/aquarius-lp/src/lib.rs:262`). A user who calls the vault directly is refused when the
money has to come from the strategy.

Why a separate contract and not a timestamp inside the strategy:

| Alternative | Problem |
|---|---|
| Lock by caller | The strategy only sees the vault. Any deposit would restart the wait for everyone, and anyone could keep a vault locked with dust deposits. |
| Unlock each deposit separately | Vault shares are interchangeable: a new user could leave on an old deposit's unlock. Emergency exits would wait too. |
| Penalty for leaving early | The strategy cannot tell who is leaving, so everyone would pay. |

Holding the shares ties the wait to the user who leaves, survives transfers between accounts, and
never touches other depositors, `rebalance`, `rescue` or fee distribution (tests in
`contracts/aquarius-lp/src/test_vault.rs`).

**Limit.** The cooldown covers money that has to come out of the strategy. Money idle in the vault
never entered it, and the vault pays it out directly with no wait. Integrators should send exits
through the exit contract and keep little money idle.

A withdrawal pays from idle first and then redeems just enough liquidity
(`contracts/aquarius-lp/src/lib.rs:257`). It delivers exactly the amount asked or fails.

## 6. Roles

| Role | Can | Cannot |
|---|---|---|
| Keeper | `invest`, `divest`, `harvest`, pause | choose a recipient, trade away from the feed price, lose more than `max_slippage_bps` of the balance per day on principal (`contracts/aquarius-lp/src/lib.rs:104`) |
| Admin | allowlist the vault, replace the keeper, change the two caps, lower the price limits, pause and unpause, hand over the role in two steps | raise a price limit, change pool, feed or exit contract, take funds, stop withdrawals, upgrade the code |
| Admin, dead feed only | `emergency_unwind`: redeem everything to idle (`contracts/aquarius-lp/src/lib.rs:442`) | use it while the feed answers |
| Anyone | `extend_ttl`, all views | |

Pausing stops deposits and `invest`. It never stops withdrawals or `divest`.

## 7. Parameters

| Parameter | Meaning | Hard cap | Later changes |
|---|---|---|---|
| `max_invested` | Most the liquidity may be worth after an `invest` | none | any |
| `max_pool_share_bps` | Most of the pool the strategy may own after an `invest` | 5,000 | any |
| `max_slippage_bps` | Most one trade may lose against the feed, and all keeper trades of a day together | 500, and at least the pool fee + 30 | down only |
| `max_deviation_bps` | Widest gap between pool and feed at which the keeper may trade | 500 | down only |
| `exit_cost_bps` | Held back from the liquidity's value | 500, and at least the pool fee | never |
| `max_age` | Oldest price accepted | 3,600 s | never |
| `cooldown` | Wait before a claim | 7 days | never |
