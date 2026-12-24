# Tranche 2: XLM and Stablecoin Liquidity Provision Strategy using Aquarius

Maps every Tranche 2 deliverable to its evidence.

- Live dApp: https://the-strategists-demo.vercel.app/#aquarius
- Deployment and scenarios: [`demo/aquarius-lp`](../../demo/aquarius-lp/README.md)
- Every scenario transaction: [`run-log.md`](../../demo/aquarius-lp/run-log.md)

Short names below: **ECON** = [`economic-design.md`](../strategies/aquarius-lp/economic-design.md),
**ARCH** = [`architecture.md`](../strategies/aquarius-lp/architecture.md),
**THREAT** = [`threat-model.md`](../strategies/aquarius-lp/threat-model.md).

## Research and design

| Deliverable | Evidence |
|---|---|
| How yield accrues: trading fees, incentives, emissions | ECON 1 and 2 |
| Expected returns, impermanent loss, swap costs of single-sided entry, withdrawal dynamics | ECON 2, 3, 4, 6 |
| Evaluate and prioritize pools, stablecoin and XLM-paired, including XLM/yXLM | ECON 5 |
| Architecture: deposits in XLM or stablecoins, automated swaps, tracking, configurable pool and safety parameters | ARCH 1, 2, 4, 7 |
| Documentation | This repository |
| Community feedback on pools, incentives and risk limits | Open: the questions are in ECON 8 |

## Threat modeling and risk analysis

| Risk named in the submission | Evidence |
|---|---|
| Inaccurate pricing feeds | THREAT T1 to T4 |
| Impermanent loss | THREAT T5, T6 |
| Liquidity depletion or insufficient depth | THREAT T7 |
| Timing attacks | THREAT T8 to T10 |
| Accounting inconsistencies | THREAT T11 to T13 |
| Mitigations: price deviation checks, slippage limits, cooldown | T2, T8, T9 and ARCH 5 to 7 |

## Implementation

| Deliverable | Evidence |
|---|---|
| Deposit into DeFindex vaults | `contracts/aquarius-lp`, `deposit`; demo, deposits |
| Swaps to a balanced ratio | `contracts/aquarius-lp/src/pool.rs`, `enter` |
| Provide liquidity to Aquarius pools | same; pools on Aquarius's testnet router |
| Track user principal, LP position and trading fees | `report` and `position`, per vault; each user's part is their vault shares; ARCH 4 |
| Cooldown before withdrawals | `contracts/exit-cooldown`; ARCH 5 |
| Distribute fee yield in the underlying asset | Vault share price and fee split; ARCH 4; demo table |

## Testing and deployment

| Scenario | Evidence |
|---|---|
| Testnet deployment | `testnet.aquarius-lp.json`, demo README |
| Deposits using XLM and stablecoins | Demo, two markets |
| Automated swaps and liquidity on Aquarius | Demo, "Swap and liquidity" |
| Fee accrual and correct attribution | Demo, two periods and the reconciliation table; test `fees_match_the_pool_to_the_stroop` |
| Cooldown enforcement and correct withdrawals | Demo: early exits refused (simulated, so there is no transaction), later ones paid; tests in `test_vault.rs` |
| Resilience to changing liquidity and prices | Demo, stress market, with a price feed we control |

Tests: `cargo test` runs 202: 48 for the strategy, 9 for the exit cooldown, 145 for the Tranche 1
strategy, which did not change. The strategy's integration tests run against the compiled DeFindex vault and
Aquarius's protocol 25 contracts, an earlier release than the one on testnet, where the demo runs.

## Decisions

- **The cooldown is its own contract, in front of the vault.** The strategy only sees the vault, so a
  lock inside it would delay everyone. ARCH 5 compares the alternatives.
- **One asset, one pool, one vault per strategy.** XLM and stablecoins are two deployments of the same
  code.
- **No live price, no operation.** Nothing is ever valued at a stored price.
- **Fees, rewards and price moves are counted apart.**

## Differences from the submission

- **XLM/yXLM is supported by the contract but not demonstrated.** The Reflector feeds we checked publish
  no yXLM price, and the strategy does not assume the peg. The demo uses XLM/TUSDC and TUSDC/TUSDT.
- **The pool is chosen at deployment.** Using another pool means deploying another instance.
- **Principal is tracked per vault, not per user.** A user's part is their vault shares.
- **Each exit is charged a fixed reserve** (1.5% in the XLM market, 0.3% in the stablecoin one). What the exit does
  not use stays with the remaining depositors.
- **Users leave through the exit contract**, with two transactions. Money idle in the vault is paid by the
  vault directly, without a cooldown.
- **The vault's fee applies to the whole gain**, price moves included, not to trading fees alone. The
  strategy reports trading fees separately.
- **Swaps and liquidity are triggered by a keeper**, not inside the user's deposit. On testnet it is run by hand.
- **AQUA rewards are shown in tests only.** Test pools receive none.
- **Fee yields on Aquarius are low today**: between 1.1% and 1.6% a year on XLM/USDC and close to zero on the deep
  stablecoin pools (ECON 2).
- Stablecoins on testnet are test tokens. The contracts have not been audited.
