#!/usr/bin/env bash
# Keeps the XLM and TUSDC markets moving for visitors of the dApp. Each tick, per market:
#   1. brings the pool back to Reflector's price, as arbitrage would
#   2. moves idle vault money into the strategy and invests one step of it
#   3. trades back and forth once, so that the pool earns a fee
#   4. every FEES_EVERY_S, books, locks and distributes the vault fee
# Best effort: a failed step is logged and the next tick tries again. No price is pushed: the feed is live.
# Usage: ./keeper.sh once | ./keeper.sh loop [seconds, default 1800]
LOG=/dev/null
source "$(dirname "${BASH_SOURCE[0]}")/_lib.sh"
export LOG
FEES_EVERY_S=21600
d() { "$HERE/aquarius-lp/demo.sh" "$@" 2>&1 | grep -v '^[^a-zA-Z❌]' | tail -1 | cut -c1-200 || true; }
units() { python3 -I -c 'import sys; print(int(sys.argv[1])//10**7)' "$1"; }

tick() { # <market> <most invested per tick> <trade size>
  market "$1"
  local idle step
  d arb "$1"
  idle="$(units "$(bal "$A_TOK" "$VAULT")")"
  (( idle >= 1 )) && d allocate "$1" "$idle"
  step="$(units "$(bal "$A_TOK" "$STRATEGY")")"; (( step > $2 )) && step="$2"
  # A few tokens stay idle after every exit; not worth a trade.
  (( step >= 20 )) && d invest "$1" "$step"
  d volume "$1" "$3" 1
}

once() {
  echo "[$(date -u '+%F %T')] tick"
  tick xlm 500 2000; tick usdc 4000 20000
  local last now; last="$(state_get keeper_fees_at)"; now="$(date +%s)"
  if (( now - ${last:-0} >= FEES_EVERY_S )); then d fees xlm; d fees usdc; state_set keeper_fees_at "$now"; fi
}

case "${1:-}" in
  once) once ;;
  loop) while true; do once || true; sleep "${2:-1800}"; done ;;
  *) sed -n 2,9p "$0"; exit 1 ;;
esac
