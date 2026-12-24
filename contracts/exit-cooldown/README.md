# Exit cooldown

Makes users of a DeFindex vault wait before they leave. A user hands over vault shares (`request`),
waits, and redeems them (`claim`). `cancel` returns the shares at any time. One day after the unlock
a request expires and has to be made again (`request` with 0 shares).

It has no admin, no fee and no upgrade. It works together with a strategy that pays user exits only
to this contract, such as [`contracts/aquarius-lp`](../aquarius-lp). Money idle in the vault is paid by
the vault itself, without a wait.

| Function | Returns |
|---|---|
| `request(vault, user, shares)` | unlock time; adding shares restarts the wait |
| `claim(vault, user, min_amount)` | amount paid, measured from what arrived |
| `cancel(vault, user)` | shares returned |
| `get_request(vault, user)`, `cooldown()`, `asset()` | views |

Constructor: `asset` of the vaults served, `cooldown` in seconds, from 1 to 7 days.
Why it is a separate contract: [architecture, section 5](../../docs/strategies/aquarius-lp/architecture.md).

Not audited.
