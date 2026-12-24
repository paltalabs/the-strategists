# Aquarius liquidity strategy: threat model and risk analysis

What can go wrong, what the contracts do about it, and what risk is left. Assumes
[`architecture.md`](./architecture.md). References are `file:line` from the repository root; every
mitigation says whether the contract enforces it or an operator has to.

## 1. Trust model

| Actor | Trusted to | If that fails |
|---|---|---|
| Vault | Call the strategy correctly | It is allowlisted, and can only move its own position |
| Vault manager | Move idle money in and out | Can keep money idle, cannot send it elsewhere through the strategy |
| Strategy admin (should be a multisig) | Choose the vault and the keeper | Cannot take funds, stop withdrawals, change pool or feed, or loosen a price limit |
| Keeper (bot key) | Trade at sensible times | Every trade of principal is checked against the feed; daily loss limit |
| Price feed | Report market prices | A wrong price must also agree with the pool before the keeper can trade. It does move `balance` (T2) |
| Aquarius pool | Follow its published behavior | Aquarius can upgrade and pause pools (T14) |
| Users | Nothing | |

**Assumptions.** The admin is a multisig. Someone watches the feed, the pool and the keeper. The
pool has arbitrage, so its price follows the market. Both tokens move exactly the amount a transfer
says. Both tokens' issuers have been reviewed before choosing the pool.

**Invariants the contract enforces**

- `I1` The pool's current price never enters `balance` (`contracts/aquarius-lp/src/pool.rs:61`).
- `I2` No operation uses an old price (`contracts/aquarius-lp/src/oracle.rs:10`).
- `I3` Money leaves only to the vault or to the exit contract (`contracts/aquarius-lp/src/lib.rs:262`).
- `I4` `withdraw` delivers exactly the amount asked or changes nothing (`contracts/aquarius-lp/src/lib.rs:257`).
- `I5` No role can loosen a price limit after deployment (`contracts/aquarius-lp/src/lib.rs:483`).
- `I6` Fees, emissions and principal are separate counters (`contracts/aquarius-lp/src/storage.rs:82`).
- `I7` The exit contract pays a user only from that user's own shares (`contracts/exit-cooldown/src/lib.rs:148`).

## 2. Inaccurate price feeds

**T1. The feed stops.** Every operation that needs a price fails; nothing trades or is paid at a
guessed price. The vault cannot process deposits or withdrawals while liquidity is held. The admin
can then, and only then, call `emergency_unwind`, which returns everything to idle; idle money needs
no price (`contracts/aquarius-lp/src/lib.rs:442`).
*Left:* funds wait until the feed returns or the admin acts. During the unwind the pool's price is
not checked against anything but the admin's own minimum.
*Tests:* `a_dead_or_stale_feed_fails_every_priced_call`, `a_dead_feed_blocks_the_vault_until_the_position_is_unwound`.

**T2. The feed is wrong.** The keeper cannot trade when feed and pool disagree by more than
`max_deviation_bps` (`contracts/aquarius-lp/src/pool.rs:78`), and swaps need the feed's price minus
`max_slippage_bps`. `balance` does follow a wrong feed: too high, and people leaving are overpaid by
the rest; too low, and people entering get too much.
*Left:* accepted, bounded by choosing a feed that aggregates several markets. A withdrawal at an
inflated price usually fails, because the pool will not pay it. *Operator:* alert on the gap between
feed and pool, and pause.

**T3. The feed lags.** Feeds update every 5 minutes, so after a fast move the pool is ahead of the
feed. Exits that need liquidity may be refused until they meet again, and the balance moves in
steps. The cooldown keeps a user from choosing the exact moment of an exit paid by the strategy.
*Left:* the balance moves in steps, small for pairs that move together
and larger for XLM against a stablecoin. *Operator:* prefer correlated pairs, keep little idle money.

**T4. A caller makes the feed read fail on purpose**, for example by spending the transaction's
resources. There is no fallback to exploit: the call fails (`I2`).

## 3. Impermanent loss

**T5. The pair moves apart.** Not preventable: it is the cost of the business. It appears in
`balance` at once and never as a fee gain, so nobody is charged on it. Figures in
[`economic-design.md`](./economic-design.md), section 3.
*Tests:* `a_price_move_shows_up_as_impermanent_loss_not_as_fees`.

**T6. A stablecoin loses its peg.** A stable pool fills with the weak token. The position is valued
at the cheaper token as soon as the feed shows it (`contracts/aquarius-lp/src/pool.rs:61`), and a
token above its peg does not raise the value. *Left:* the loss itself.
*Tests:* `a_depeg_lowers_a_stable_position_and_a_premium_does_not_raise_it`.

## 4. Thin or drained pools

**T7. Liquidity leaves the pool.** The value of the position does not depend on depth, but the cost
of leaving does. `invest` refuses to own more than `max_pool_share_bps`. An exit the pool cannot fill
at a fair price fails instead of selling at any price; the keeper leaves in steps with `divest`.
*Left:* in a very thin pool, exits wait. *Operator:* watch the strategy's share of the pool.
*Tests:* `a_depleted_pool_never_pays_out_less_than_asked`, `a_position_too_big_for_one_trade_leaves_in_steps`.

## 5. Timing attacks

**T8. Pushing the pool around a deposit or withdrawal.** The value formulas use the invariant, so a
push does not move `balance`; the attacker only pays the swap fee, part of it to the strategy.
Deposits never trade. The keeper's trades are refused in a pushed pool.
*Tests:* `swapping_in_the_pool_cannot_move_the_balance`,
`a_sandwich_around_deposit_and_withdraw_loses_money`, `the_keeper_cannot_trade_against_a_pushed_pool`.

**T9. Coming and going to leave the costs to others.** Exits paid by the strategy go through the
cooldown; calling the vault directly is refused, and moving shares to another account does not help.
A matured request expires after a day. *Left:* money idle in the vault is paid by the vault with no
wait, up to the idle amount. *Operator:* keep idle money low.
*Tests:* `a_user_cannot_leave_before_the_cooldown_by_any_route`,
`money_idle_in_the_vault_is_paid_without_a_cooldown`,
`a_request_expires_and_can_be_made_again_without_new_shares`.

**T10. Using the cooldown to block others.** A request belongs to one user and one vault. Deposits by
others do not restart it. Rebalances, rescue and fees never wait.
*Tests:* `one_users_deposit_does_not_restart_anyone_elses_cooldown`, `rebalance_rescue_and_fees_never_wait`.

## 6. Accounting

**T11. Inflating the share price.** Virtual shares make the first-depositor attack a loss, rounding
always favors the strategy, and tokens sent by strangers are a gift to depositors. LP tokens sent
in are ignored. *Tests:* `the_first_depositor_cannot_inflate_the_share_price`,
`tokens_sent_by_strangers_create_no_position_and_no_price_dependency`.

**T12. Fees attributed wrongly.** Fees are measured from the growth of the pool's invariant per LP
share, reset past the fee the strategy itself just paid. The test compares them with the pool's own
numbers. One vault at a time holds the strategy, so one vault cannot pass entry costs to another.
*Tests:* `fees_match_the_pool_to_the_stroop`, `a_new_deposit_does_not_dilute_earlier_fees`,
`a_second_vault_waits_until_the_first_has_left`, `fees_are_split_between_users_partner_and_protocol`.
*Left:* the vault charges its fee on the change in balance, price gains included.

**T13. Exits that hurt those who stay.** Each leaver's exit cost comes out of the amount held back
from that leaver's part; what is not used goes to those who stay.
*Tests:* `exits_never_take_from_whoever_stays`.

## 7. Aquarius integration

**T14. Aquarius changes or pauses a pool.** Its admins can upgrade pools and stop deposits, swaps or
claims. If swaps stop, exits that need the pool stop too. *Left:* accepted; the strategy calls the
pool directly, so it does not depend on the router. *Operator:* watch the pool's version and state.

**T15. A pool returns something unexpected.** The strategy measures what it spent and what the new LP
shares are worth instead of trusting the returned amounts, and all conversions are checked.

**T16. A hostile pool or reward route.** Both are fixed at deployment; no role can change them.

## 8. Roles

**T17. Stolen keeper key.** It can trade back and forth. Each trade is bounded, and all of a day's
trades together may lose at most `max_slippage_bps` of the balance
(`contracts/aquarius-lp/src/lib.rs:104`). The day turns at midnight UTC, so two days' worth can fall
close together. It can also sell unclaimed rewards at a bad price: reward tokens have no feed, and
the keeper sets the minimum. The admin replaces the key in one transaction.
*Tests:* `keeper_trades_cannot_lose_more_than_the_daily_limit`.

**T18. Stolen admin key.** It can stop deposits, allowlist another vault once the current one has
left, and replace the keeper, which leads to T17. With a dead feed it can unwind at a bad price.
*Operator:* a multisig.

**T19. A limit so tight that nobody can leave.** Slippage can never be set below the pool fee plus
0.30%. *Tests:* `price_limits_can_only_be_tightened`, `a_wrong_deployment_stores_nothing`.

## 9. The exit contract

**T20. Shares trapped or taken.** There is no admin. `cancel` always returns the shares. Payouts are
measured from the tokens that arrived, so a fake vault only harms its own caller.
*Tests:* `a_hostile_vault_cannot_reach_other_peoples_shares`, `only_the_user_can_act_on_their_request`,
`the_minimum_is_checked_against_what_arrived_not_what_the_vault_says`.

**T21. Contract state expires.** Every state-changing call extends the lifetime of the state it uses, and
anyone can call `extend_ttl` on the strategy. An expired entry can be restored; it is not lost.

## 10. What an operator should watch

| Signal | Act when |
|---|---|
| Age of the feed's price | over 10 minutes |
| Pool price against the feed | over half of `max_deviation_bps` for 15 minutes |
| Strategy's share of the pool | over 20% |
| Money idle in the vault | over 5% of its total |
| Keeper cost of the day | over half of the limit |
| Pool version or paused state | any change |

## 11. Before mainnet

External audit of both contracts. A multisig admin. Alerts for section 10. A small `max_invested` at
first. Neither contract has been audited.
