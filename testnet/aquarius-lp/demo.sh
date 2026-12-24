#!/usr/bin/env bash
# Testnet demo of the Aquarius LP strategy. One subcommand per step; every transaction is
# appended to demo/aquarius-lp/run-log.md with its hash. <m> is a market: xlm, usdc or stress.
#
#   ./demo.sh mint <user> <tusdc>              mint TUSDC to ts-alice, ts-bob or any address
#   ./demo.sh deposit <m> <user> <amount>      user deposits into the vault (stays idle there)
#   ./demo.sh allocate <m> <amount>            vault manager moves idle funds into the strategy
#   ./demo.sh invest <m> <amount>              keeper swaps to the pool ratio and provides liquidity
#   ./demo.sh divest <m> <lp|all>              keeper redeems LP shares back to idle
#   ./demo.sh volume <m> <amount> <rounds>     trader swaps back and forth: real pool fees
#   ./demo.sh arb <m>                          trader brings the pool price back to the feed's
#   ./demo.sh push <m> <amount>                trader sells the asset and leaves the pool skewed
#   ./demo.sh drain <percent>                  the provider removes liquidity from the stress pool
#   ./demo.sh refill <amount>                  the provider adds liquidity to the stress pool
#   ./demo.sh price <price_14dp>               sets the TVOL price on the stress feed
#   ./demo.sh fees <m>                         vault reports gains, locks its fee and distributes it
#   ./demo.sh request <m> <user> <shares|all>  user hands vault shares to the exit cooldown
#   ./demo.sh claim <m> <user>                 user is paid, once the cooldown has passed
#   ./demo.sh harvest <m>                      keeper books fees and sells pool rewards, if any
#   ./demo.sh unwind <m> <min_out>             admin leaves the pool while the feed is dead
#   ./demo.sh refused <label> <contract> <signer> -- <fn> [args]   records a call that must fail
#   ./demo.sh books <m>                        prints and records the strategy's books
source "$(dirname "${BASH_SOURCE[0]}")/_lib.sh"
A="$(addr "$ADMIN_ID")"; LP="$(addr "$LP_ID")"

pool_swap() { # <description> <token in> <raw amount>
  local i; i="$(idx "$POOL" "$2")"
  tx "$1" "$POOL" "$LP_ID" -- swap --user "$LP" --in_idx "$i" --out_idx $((1 - i)) --in_amount "$3" --out_min 1
}

case "${1:-}" in
  mint)
    to="$2"; [[ "$to" == G* ]] || to="$(addr "$2")"
    tx "Mint $3 TUSDC to $2" "$(state_get usdc)" "$ADMIN_ID" -- mint --to "$to" --amount "$(amt "$3")" ;;
  deposit)
    market "$2"; a="$(amt "$4")"
    tx "$3 deposits $4 $A_SYM into the $M vault" "$VAULT" "$3" -- deposit --amounts_desired "[\"$a\"]" --amounts_min "[\"$a\"]" --from "$(addr "$3")" --invest false ;;
  allocate)
    market "$2"
    tx "Vault manager moves $3 $A_SYM into the $M strategy" "$VAULT" "$ADMIN_ID" -- rebalance --caller "$A" --instructions "[{\"Invest\":[\"$STRATEGY\",\"$(amt "$3")\"]}]" ;;
  invest)
    market "$2"
    tx "Keeper swaps to the pool ratio and provides liquidity with $3 $A_SYM ($M)" "$STRATEGY" "$KEEPER_ID" -- invest --amount "$(amt "$3")" ;;
  divest)
    market "$2"; lp="$3"; [[ "$lp" == all ]] && lp="$(view "$STRATEGY" -- report | jq -r .lp)"
    tx "Keeper redeems $lp LP shares to idle ($M)" "$STRATEGY" "$KEEPER_ID" -- divest --lp "$lp" ;;
  volume)
    market "$2"
    for ((n = 1; n <= $4; n++)); do
      before="$(bal "$B_TOK" "$LP")"
      pool_swap "Trader swaps $3 $A_SYM into the $M pool ($n/$4)" "$A_TOK" "$(amt "$3")"
      pool_swap "Trader swaps back ($n/$4)" "$B_TOK" "$(( $(bal "$B_TOK" "$LP") - before ))"
    done ;;
  arb)
    market "$2"
    i="$(idx "$POOL" "$A_TOK")"; r="$(view "$POOL" -- get_reserves)"
    read -r side raw < <(python3 -I -c '
import json,math,sys
r,i,pa,pb,kind=json.loads(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]),int(sys.argv[4]),sys.argv[5]
a,b=int(r[i]),int(r[1-i])
ta=(a+b)//2 if kind=="usdc" else math.isqrt(a*b*pb//pa)
tb=(a+b)//2 if kind=="usdc" else a*b//ta
print(*(("asset",ta-a) if ta>a else ("pair",tb-b)))' "$r" "$i" "$(usd "$A_NAME" "$M_FEED")" "$(usd "$B_NAME" "$M_FEED")" "$M")
    if (( raw < ONE )); then echo "the $M pool is already at the feed price"; exit 0; fi
    [[ "$side" == asset ]] && t="$A_TOK" || t="$B_TOK"
    pool_swap "Trader brings the $M pool back to the feed price" "$t" "$raw" ;;
  push)
    market "$2"; pool_swap "Trader sells $3 $A_SYM and leaves the $M pool skewed" "$A_TOK" "$(amt "$3")" ;;
  drain)
    market stress; share="$(view "$POOL" -- share_id | tr -d '"')"
    n="$(python3 -I -c 'import sys; print(int(sys.argv[1])*int(sys.argv[2])//100)' "$(bal "$share" "$LP")" "$2")"
    tx "Provider removes $2% of its liquidity from the stress pool" "$POOL" "$LP_ID" -- withdraw --user "$LP" --share_amount "$n" --min_amounts '["0","0"]' ;;
  refill)
    market stress; a="$(amt "$2")"
    r="$(view "$POOL" -- get_reserves)"; i="$(idx "$POOL" "$A_TOK")"
    want="$(python3 -I -c '
import json,sys
r,i,a=json.loads(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3])
v=[0,0]; v[i]=a; v[1-i]=a*int(r[1-i])//int(r[i])+1; print(json.dumps([str(x) for x in v]))' "$r" "$i" "$a")"
    tx "Provider adds $2 TUSDC and the matching TVOL to the stress pool" "$POOL" "$LP_ID" -- deposit --user "$LP" --desired_amounts "$want" --min_shares 0 ;;
  price)
    ts=$(( $(date +%s) / 300 * 300000 ))
    tx "Stress feed: TVOL at $2 (14 decimals), TUSDC at 1" "$(state_get stress_feed)" "$ADMIN_ID" -- set_price --updates "[\"$ORACLE_ONE\",\"$2\"]" --timestamp "$ts"
    state_set stress_price "$2" ;;
  fees)
    market "$2"
    tx "Vault books the $M strategy's gain or loss" "$VAULT" "$ADMIN_ID" -- report
    tx "Vault manager locks the vault fee on the gain ($M)" "$VAULT" "$ADMIN_ID" -- lock_fees
    tx "Fees distributed to the partner and the protocol ($M)" "$VAULT" "$ADMIN_ID" -- distribute_fees --caller "$A" ;;
  request)
    market "$2"; u="$(addr "$3")"; s="$4"; [[ "$s" == all ]] && s="$(bal "$VAULT" "$u")" || s="$(amt "$s")"
    tx "$3 requests an exit of $(fmt "$s") shares from the $M vault" "$GATE" "$3" -- request --vault "$VAULT" --user "$u" --shares "$s" ;;
  claim)
    market "$2"
    tx "$3 claims the exit after the cooldown ($M)" "$GATE" "$3" -- claim --vault "$VAULT" --user "$(addr "$3")" --min_amount "${4:-1}" ;;
  harvest)
    market "$2"
    tx "Keeper harvests the $M strategy" "$STRATEGY" "$KEEPER_ID" -- harvest --from "$(addr "$KEEPER_ID")" --data '"00000000000000000000000000000001"' ;;
  unwind)
    market "$2"
    tx "Admin unwinds the $M position while the feed is dead" "$STRATEGY" "$ADMIN_ID" -- emergency_unwind --min_out "$(amt "$3")" ;;
  refused)
    label="$2"; id="$3"; src="$4"; shift 4
    if out="$(stellar contract invoke --id "$id" --source-account "$src" --network "$NET" --send no "$@" 2>&1)"; then die "expected a refusal: $label → $out"; fi
    code="$(grep -oE 'Error\([A-Za-z]+, #?[A-Za-z0-9]+\)' <<<"$out" | head -1)"
    [[ -n "$code" ]] || { echo "$out" >&2; die "failed for another reason: $label"; }
    log_row "REFUSED: $label" "$code" ""
    echo "refused as expected: $label ($code)" ;;
  books)
    market "$2"; r="$(view "$STRATEGY" -- report)"
    log_row "Books of the $M strategy" "$(jq -rc 'to_entries|map("\(.key)=\(.value)")|join(" ")' <<<"$r")" ""
    jq -c . <<<"$r"
    for u in "${USERS[@]}"; do echo "$u shares $(fmt "$(bal "$VAULT" "$(addr "$u")")")"; done ;;
  *) sed -n 2,24p "$0"; exit 1 ;;
esac
