#!/usr/bin/env bash
# The full test scenario, in order. Every step lands in demo/aquarius-lp/run-log.md.
#   ./scenario.sh period1   XLM and TUSDC markets: two users deposit, the keeper invests, others trade
#   ./scenario.sh period2   fees are split, one user leaves, more trading, the other leaves half
#   ./scenario.sh stress1   stress market, our own feed: deposits
#   ./scenario.sh stress2   skewed pool, price move, drained pool, dead feed, everyone leaves
source "$(dirname "${BASH_SOURCE[0]}")/_lib.sh"
d() { "$HERE/aquarius-lp/demo.sh" "$@"; }
section() { log_row "**$1**" "-" ""; echo "== $1"; }
A_ALICE="$(addr ts-alice)"

# The two ways a user might try to skip the wait. Both must fail.
no_shortcut() { # <market> <user>
  market "$1"; local u shares; u="$(addr "$2")"; shares="$(bal "$VAULT" "$u")"
  d refused "$2 withdraws straight from the $1 vault, without the cooldown" "$VAULT" "$2" -- withdraw --withdraw_shares "$shares" --min_amounts_out '["0"]' --from "$u"
}
too_early() { # <market> <user>
  market "$1"
  d refused "$2 claims from the $1 market before the cooldown ends" "$GATE" "$2" -- claim --vault "$VAULT" --user "$(addr "$2")" --min_amount 1
}
# Sleeps until the user's request unlocks.
wait_unlock() { # <market> <user>
  market "$1"; local at now
  at="$(view "$GATE" -- get_request --vault "$VAULT" --user "$(addr "$2")" | jq -r .unlock_at)"; now="$(date +%s)"
  (( at + 6 > now )) && sleep $(( at + 6 - now )) || true
}

period1() {
  section "Period 1: both users deposit XLM and TUSDC"
  d mint ts-alice 5000; d mint ts-bob 3000
  d deposit usdc ts-alice 5000; d deposit usdc ts-bob 3000
  d deposit xlm ts-alice 600; d deposit xlm ts-bob 400
  d allocate usdc 8000; d allocate xlm 1000
  d arb xlm
  d invest usdc 4000; d invest usdc 4000
  d invest xlm 500; d arb xlm; d invest xlm 500
  d books usdc; d books xlm
  no_shortcut usdc ts-alice; no_shortcut xlm ts-alice

  section "Trading: every swap pays a fee to the pool"
  d volume usdc 40000 15; d volume xlm 8000 6; d arb xlm
  d books usdc; d books xlm
}

period2() {
  section "Fees are booked and split"
  d harvest usdc; d harvest xlm
  d fees usdc; d fees xlm

  section "ts-alice leaves both markets through the cooldown"
  d request usdc ts-alice all; d request xlm ts-alice all
  too_early usdc ts-alice; too_early xlm ts-alice

  section "Period 2: more trading while ts-alice waits"
  d volume usdc 40000 12; d volume xlm 8000 4; d arb xlm
  wait_unlock xlm ts-alice
  d claim usdc ts-alice; d claim xlm ts-alice
  d books usdc; d books xlm
  d fees usdc; d fees xlm

  section "ts-bob leaves half after the second period"
  d request usdc ts-bob 1500; d request xlm ts-bob 200
  too_early usdc ts-bob
  wait_unlock xlm ts-bob
  d arb xlm
  d claim usdc ts-bob; d claim xlm ts-bob
  d books usdc; d books xlm
}

stress1() {
  section "Stress market: deposits and first liquidity"
  d price $ORACLE_ONE
  d mint ts-alice 6000; d mint ts-bob 5000
  d deposit stress ts-alice 6000; d deposit stress ts-bob 5000
  d allocate stress 11000
}

stress2() {
  local lp n
  market stress
  d price $ORACLE_ONE
  d refused "Keeper invests 5,000 at once: too large for this pool" "$STRATEGY" "$KEEPER_ID" -- invest --amount "$(amt 5000)"
  for n in 1 2 3 4; do d invest stress 2500; d arb stress; done
  d books stress

  section "Someone skews the pool by selling 30,000 TUSDC"
  d push stress 30000
  d books stress
  d refused "Keeper invests while the pool is away from the feed price" "$STRATEGY" "$KEEPER_ID" -- invest --amount "$(amt 500)"
  d arb stress

  section "TVOL falls 10%: impermanent loss, not fees"
  d price 90000000000000
  d refused "Keeper redeems before the pool has followed the feed" "$STRATEGY" "$KEEPER_ID" -- divest --lp 10000000
  d arb stress
  d books stress

  section "The provider removes 90% of the pool"
  d drain 90
  d books stress
  d price 90000000000000
  d refused "Keeper adds liquidity past the pool share cap" "$STRATEGY" "$KEEPER_ID" -- invest --amount "$(amt 100)"
  lp="$(view "$STRATEGY" -- report | jq -r .lp)"
  d refused "Keeper redeems everything at once into the thin pool" "$STRATEGY" "$KEEPER_ID" -- divest --lp "$lp"
  d refill 100000
  d divest stress "$((lp / 4))"
  d books stress

  section "The feed dies: nothing is priced until the admin unwinds"
  d request stress ts-alice all
  d request stress ts-bob all
  sleep 660
  d refused "Balance with a dead feed" "$STRATEGY" "$ADMIN_ID" -- balance --from "$VAULT"
  d refused "ts-alice claims with a dead feed" "$GATE" ts-alice -- claim --vault "$VAULT" --user "$A_ALICE" --min_amount 1
  d unwind stress 5000
  d claim stress ts-alice; d claim stress ts-bob
  d books stress
}

case "${1:-}" in period1) period1 ;; period2) period2 ;; stress1) stress1 ;; stress2) stress2 ;; *) sed -n 2,7p "$0"; exit 1 ;; esac
