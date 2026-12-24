# Aquarius liquidity strategy: economic design

What the strategy earns, what it costs, which pools are worth entering, and which are not. The
contract is described in [`architecture.md`](./architecture.md).

Market figures were read from Aquarius's public API (`amm-api.aqua.network/pools/`) for Stellar
mainnet on 2026-12-24 at 12:31 UTC. They are one day's snapshot, not a forecast.

## 1. Where the yield comes from

| Source | How it accrues | How the strategy treats it |
|---|---|---|
| Trading fees | Each swap leaves a fee in the pool (0.01% to 1%, set per pool). Aquarius keeps half of it on the pools measured; the rest raises the value of every LP share. | The yield of the strategy. Compounds by itself, no claim needed. Counted in `fees`. |
| Reward emissions | AQUA streamed to pools chosen by AQUA holders' votes. Must be claimed. | Optional. Sold for the deposited asset, counted in `emissions`, never mixed with fees. |
| Extra incentives | Tokens a project adds to a pool for a period, sometimes claimed off the pool. | Not used. |

Fees are paid by traders for a service, and the strategy never lends, so the return does not come
from interest. Emissions are a subsidy: they depend on votes and on AQUA's price and can stop at any
time, so no return in this document counts on them.

## 2. Expected returns today

Yields per year, for providers, in the main XLM and stablecoin pools. The API publishes a fee yield without saying
what period it covers; the next column is what that day's volume alone would pay.

| Pool | Type, fee | Liquidity | Volume, 24 h | Fee yield, API | Fee yield, from 24 h volume | AQUA yield |
|---|---|---|---|---|---|---|
| XLM / USDC | constant product, 0.1% | $1,641,521 | $99,536 | **1.63%** | 1.11% | 0.15% |
| XLM / yXLM | stable, 0.1% | $686,870 | $1,313 | 0.45% | 0.03% | 0.04% |
| XLM / SolvBTC | constant product, 0.1% | $4,925,579 | $79,312 | 0.36% | 0.29% | 0.17% |
| XLM / AQUA | constant product, 0.3% | $906,548 | $913 | 0.15% | 0.06% | 0.18% |
| AQUA / USDC | constant product, 0.3% | $359,851 | $3,919 | 1.04% | 0.60% | 0.73% |
| USDC / yUSDC | stable, 0.01% | $643,791 | $9,221 | 0.05% | 0.03% | 0.11% |
| USDGLO / USDC | stable, 0.1% | $425,455 | $10 | 0.02% | 0.0004% | 0 |
| PYUSD / USDC | stable, 0.1% | $8,029,744 | $287 | 0.01% | 0.0007% | 0.06% |
| USDT0 / USDC | stable, 0.01% | $2,898,983 | $2,250 | 0.003% | 0.001% | 0.03% |

The honest reading: **stable pools on Aquarius earn almost nothing in fees today.** They are deep
and hardly traded. Only XLM/USDC pays a fee yield worth the work, between 1.1% and 1.6%, and it carries impermanent loss.
More of the trading now happens in concentrated pools (XLM/USDC concentrated: $337,763 in 24 hours
on $3,296,216, fee yield 2.91% per the API), which this strategy does not support.

The second yield column is: `yearly fees to providers = daily volume * 365 * fee * 50% / liquidity`.
A pool with a 0.1% fee needs a daily volume of about 5.5% of its liquidity to pay 1% a year.

## 3. Impermanent loss

When the two tokens' prices move apart, the pool sells the one that rises. For a constant-product
pool, with XLM's dollar price changing by the first column, and before fees:

| XLM price | XLM depositor, result in XLM | USDC depositor, result in USDC | Against holding half and half |
|---|---|---|---|
| -50% | +41.4% | -29.3% | -5.7% |
| -30% | +19.5% | -16.3% | -1.6% |
| -10% | +5.4% | -5.1% | -0.1% |
| +10% | -4.7% | +4.9% | -0.1% |
| +30% | -12.3% | +14.0% | -0.9% |
| +100% | -29.3% | +41.4% | -5.7% |

A single-asset depositor takes on two things: the impermanent loss in the last column, and half an
exposure to the other token, which is usually larger. An XLM depositor ends up with fewer XLM when
XLM rises. At a 1.63% fee yield, a year of fees covers the impermanent loss of a move of about 30%
down or 40% up, but not the change in exposure.

For two tokens with the same value (stablecoins, or XLM and yXLM) impermanent loss is close to zero
while the peg holds. If it breaks, the pool fills with the weaker token: the strategy values the
whole position at the weaker token's price as soon as the feed shows it.

## 4. The cost of single-sided entry and exit

Entry swaps about half of the deposit; exit swaps about half back. Each costs the pool fee on that
half plus the price impact. For a pool at the feed price:

| Deposit, as part of the pool's reserve of that asset | Entry, 0.1% pool | Entry and exit, 0.1% pool | Entry and exit, 0.3% pool |
|---|---|---|---|
| 0.1% | 0.07% | 0.15% | 0.35% |
| 0.5% | 0.17% | 0.35% | 0.55% |
| 1% | 0.30% | 0.60% | 0.80% |
| 2.5% | 0.67% | 1.33% | 1.53% |

Most of the impact comes back if arbitrage restores the price between steps, so the keeper invests
in steps instead of all at once.

How long until fees have paid the way in and out, at the API's yields (longer at that day's volume: 33 days for
XLM/USDC, years for XLM/yXLM), for a deposit small enough
that only the fee matters:

| Pool | Round trip | Fee yield | Days to break even |
|---|---|---|---|
| XLM / USDC | 0.10% | 1.63% | 22 |
| USDC / yUSDC | 0.01% | 0.05% | 68 |
| XLM / yXLM | 0.10% | 0.45% | 81 |
| PYUSD / USDC | 0.10% | 0.01% | about 2,800 |

This is why there is a cooldown. A user who comes and goes makes the others pay for swaps that never
earned anything back.

## 5. Which pools qualify

A pool qualifies when all of these hold:

1. Type `constant_product` or `stable`, two tokens with the same number of decimals.
2. One SEP-40 feed quotes both tokens live. No feed, no fair value, no strategy.
3. The planned position stays under a quarter of the pool and can leave in steps under the slippage
   limit.
4. Fees alone, without emissions, pay the round trip in under 90 days.
5. Neither token's issuer uses its control over balances in a way the operator has not accepted.

| Priority | Pool | Verdict |
|---|---|---|
| 1 | XLM / USDC, constant product | Qualifies. The only one with a real fee yield. Volatile pair: the depositor must accept section 3. |
| 2 | XLM / yXLM, stable | Best fit for XLM holders on paper: XLM exposure is kept. **Blocked today**: the Reflector feeds checked have no yXLM price. The contract supports it as a stable pool the day a feed exists. |
| 3 | USDC / yUSDC, stable | Low cost, very low yield. Needs a yUSDC feed (the Reflector DEX feed has one) and more volume. |
| 4 | PYUSD / USDC, USDT0 / USDC, stable | Safe and deep, but fees do not pay the round trip. Watch the volume. |
| no | XLM / AQUA, XLM / SolvBTC | Two volatile tokens and a fee yield under 0.4%. |
| no | AQUA / USDC | Small, and its 0.3% fee takes over 100 days to earn back. |

Treating yXLM as always worth one XLM would remove the need for a feed, and would also hide a broken
peg from every depositor. The strategy does not do it.

## 6. Withdrawal dynamics

- An exit is paid from idle money first, then by redeeming liquidity and selling the other token.
- The value keeps moving during the cooldown; the user receives what the shares are worth at the
  claim, and can set a minimum.
- If the pool pays clearly less than the feed says (the feed moved first, or the pool is thin), the
  exit is refused and not executed at a loss. It works again once the pool catches up, normally
  within minutes. At the XLM market's limits a full exit tolerates a gap of 1%
  (test `a_full_exit_tolerates_an_ordinary_gap_between_pool_and_oracle`).
- A position too large for one trade leaves in steps through the keeper's `divest`.

## 7. Suggested limits

| Limit | XLM / USDC | Stable pair | Why |
|---|---|---|---|
| Slippage | 2% | 0.5% | Entry in steps of about 1% of the pool |
| Pool against feed | 2% | 1% | Feeds update every 5 minutes; XLM can move about 1% in that time |
| Exit cost held back | 1.5% | 0.3% | Covers the fee and the impact of a normal exit |
| Share of the pool | 25% | 25% | Above it the strategy trades against itself |
| Price age | 15 min | 15 min | Three missed updates |
| Cooldown | 3 days | 3 days | A small part of the break-even time, enough to make coming and going pointless |

The testnet deployment uses these values except the cooldown, which is 5 minutes so that anyone can
try the whole cycle.

## 8. Open questions for the community

1. Is a volatile pair acceptable for an XLM vault when the depositor may end with fewer XLM, or
   should the first mainnet vault take stablecoins only and wait for volume?
2. Should emissions be sold for the deposited asset, as here, or paid to depositors as AQUA?
3. Is three days the right cooldown? What would make you not deposit?
4. Which pools should be next: XLM/yXLM once it has a feed, or support for concentrated pools?
5. Are 2% slippage and 25% of the pool the right ceilings?
