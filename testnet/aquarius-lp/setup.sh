#!/usr/bin/env bash
# Deploys the Aquarius LP strategy on testnet, idempotently, into testnet.aquarius-lp.json.
# Pools are created on Aquarius's own testnet router. Three markets, one strategy each:
#   xlm     deposits XLM,   provides XLM/TUSDC to a constant-product pool, live Reflector prices
#   usdc    deposits TUSDC, provides TUSDC/TUSDT to a stable pool,         live Reflector prices
#   stress  deposits TUSDC, provides TUSDC/TVOL to a constant-product pool, prices we set ourselves,
#           to show price moves, a dead feed and a drained pool
# Usage: ./setup.sh pools | contracts        (run pools first)
source "$(dirname "${BASH_SOURCE[0]}")/_lib.sh"

A="$(addr "$ADMIN_ID")"; K="$(addr "$KEEPER_ID")"; LP="$(addr "$LP_ID")"; P="$(addr "$PARTNER_ID")"
T1="$ROOT/testnet.contracts.json"
state_set admin "$A"; state_set keeper "$K"; state_set partner "$P"
state_set defindex_receiver "$(jq -r .defindex_receiver "$T1")"
state_set usdc "$(jq -r .usdc "$T1")"; state_set faucet "$(jq -r .faucet "$T1")"
state_set xlm "$XLM"; state_set feed "$FEED"; state_set aqua "$AQUA"; state_set aqua_router "$AQUA_ROUTER"
USDC="$(state_get usdc)"

sorted() { python3 -I -c '
import base64,json,sys
print(json.dumps(sorted(sys.argv[1:], key=lambda s: base64.b32decode(s)[1:33])))' "$@"; }

deploy_token() { # <key> <name> <symbol>
  [[ -n "$(state_get "$1")" ]] && return
  log "deploying token $3"
  local wasm="$HERE/test-token/target/wasm32v1-none/release/test_token.wasm"
  [[ -f "$wasm" ]] || (cd "$HERE/test-token" && stellar contract build >/dev/null)
  state_set "$1" "$(retry stellar contract deploy --wasm "$wasm" --source-account "$ADMIN_ID" --network "$NET" -- \
    --admin "$A" --decimals 7 --name "$2" --symbol "$3" | tail -1)"
}

create_pool() { # <market> <init fn> <fee bps> <asset amount> <pair amount>
  market "$1"
  local tokens out first
  tokens="$(sorted "$A_TOK" "$B_TOK")"
  if [[ -z "$POOL" ]]; then
    log "creating the $1 pool on the Aquarius router"
    out="$(inv "$AQUA_ROUTER" "$LP_ID" -- "$2" --user "$LP" --tokens "$tokens" --fee_fraction "$3")"
    POOL="$(jq -r '.[1]' <<<"$out")"
    state_set "$1_pool" "$POOL"; state_set "$1_pool_index" "$(jq -r '.[0]' <<<"$out")"
  fi
  if [[ "$(state_get "$1_seeded")" != true ]]; then
    log "providing the first liquidity to the $1 pool"
    first="$(jq -r '.[0]' <<<"$tokens")"
    [[ "$first" == "$A_TOK" ]] && out="[\"$4\",\"$5\"]" || out="[\"$5\",\"$4\"]"
    # Same call, but the stable pool names the argument differently.
    local arg=--desired_amounts; [[ "$2" == init_stableswap_pool ]] && arg=--amounts
    inv "$POOL" "$LP_ID" -- deposit --user "$LP" "$arg" "$out" --min_shares 0 >/dev/null
    state_set "$1_seeded" true
  fi
}

pools() {
  deploy_token usdt "Test Tether USD" TUSDT
  deploy_token tvol "Test Volatile Token" TVOL
  local usdt tvol have; usdt="$(state_get usdt)"; tvol="$(state_get tvol)"

  if [[ "$(state_get lp_funded)" != true ]]; then
    log "minting test tokens to the liquidity provider"
    local t; for t in "$USDC" "$usdt" "$tvol"; do inv "$t" "$ADMIN_ID" -- mint --to "$LP" --amount "$(amt 2000000)" >/dev/null; done
    state_set lp_funded true
  fi
  # Creating a pool on Aquarius costs 1 test AQUA.
  stellar tx new change-trust --line "AQUA:$AQUA_ISSUER" --source-account "$LP_ID" --network "$NET" >/dev/null 2>&1 || true
  have="$(bal "$AQUA" "$LP")"
  if (( have < 4 * ONE )); then
    log "buying test AQUA for the pool fees"
    local i; i="$(idx "$AQUA_XLM_POOL" "$XLM")"
    inv "$AQUA_XLM_POOL" "$LP_ID" -- swap --user "$LP" --in_idx "$i" --out_idx $((1 - i)) --in_amount "$(amt 50)" --out_min 1 >/dev/null
  fi

  # The XLM pool opens at the live XLM/USD price.
  local xlm_in usdc_in; xlm_in="$(amt 40000)"
  usdc_in="$(python3 -I -c 'import sys; print(int(sys.argv[1])*int(sys.argv[2])//int(sys.argv[3]))' "$xlm_in" "$(usd XLM)" "$(usd USDC)")"
  create_pool xlm init_standard_pool 30 "$xlm_in" "$usdc_in"
  create_pool usdc init_stableswap_pool 10 "$(amt 50000)" "$(amt 50000)"
  create_pool stress init_standard_pool 30 "$(amt 100000)" "$(amt 100000)"
}

cooldown() { echo "${COOLDOWN:-300}"; }

deploy_strategy() { # <market> <vault name> <vault symbol> <strategy name> <max_invested> <slippage> <deviation> <exit cost> <reward json> <price max age>
  market "$1"
  if [[ -z "$GATE" ]]; then
    log "deploying the $1 exit cooldown ($(cooldown) s)"
    GATE="$(retry stellar contract deploy --wasm "$GATE_WASM" --source-account "$ADMIN_ID" --network "$NET" -- --asset "$A_TOK" --cooldown "$(cooldown)" | tail -1)"
    state_set "$1_gate" "$GATE"
  fi
  if [[ -z "$STRATEGY" ]]; then
    log "deploying the $1 strategy"
    local init other='{"vec":[{"symbol":"Other"},{"symbol":"%s"}]}' oracle risk
    oracle="$(printf '{"map":[{"key":{"symbol":"asset"},"val":'"$other"'},{"key":{"symbol":"feed"},"val":{"address":"%s"}},{"key":{"symbol":"max_age"},"val":{"u64":"%s"}},{"key":{"symbol":"pair"},"val":'"$other"'}]}' "$A_NAME" "$M_FEED" "${10}" "$B_NAME")"
    risk="$(printf '{"map":[{"key":{"symbol":"exit_cost_bps"},"val":{"u32":%s}},{"key":{"symbol":"max_deviation_bps"},"val":{"u32":%s}},{"key":{"symbol":"max_invested"},"val":{"i128":"%s"}},{"key":{"symbol":"max_pool_share_bps"},"val":{"u32":2500}},{"key":{"symbol":"max_slippage_bps"},"val":{"u32":%s}}]}' "$8" "$7" "$5" "$6")"
    init="$(printf '[{"address":"%s"},{"address":"%s"},{"address":"%s"},{"address":"%s"},%s,%s,%s]' "$A" "$K" "$GATE" "$POOL" "$oracle" "$9" "$risk")"
    STRATEGY="$(retry stellar contract deploy --wasm "$STRATEGY_WASM" --source-account "$ADMIN_ID" --network "$NET" -- --asset "$A_TOK" --init_args "$init" | tail -1)"
    state_set "$1_strategy" "$STRATEGY"
  fi
  if [[ -z "$VAULT" ]]; then
    # The vault traps if "DeFindex-Vault-" + name exceeds 32 characters.
    log "creating the $1 vault (vault fee 20%, fee receiver = partner)"
    VAULT="$(inv "$DEFINDEX_FACTORY" "$ADMIN_ID" -- create_defindex_vault \
      --roles "{\"0\":\"$A\",\"1\":\"$P\",\"2\":\"$A\",\"3\":\"$A\"}" --vault_fee 2000 \
      --assets "[{\"address\":\"$A_TOK\",\"strategies\":[{\"address\":\"$STRATEGY\",\"name\":\"$4\",\"paused\":false}]}]" \
      --soroswap_router "$SOROSWAP_ROUTER" \
      --name_symbol "{\"name\":\"$2\",\"symbol\":\"$3\"}" --upgradable false | tail -1 | tr -d '"')"
    state_set "$1_vault" "$VAULT"
  fi
  if [[ "$(view "$STRATEGY" -- is_allowed --vault "$VAULT")" != true ]]; then
    log "allowlisting the $1 vault"
    inv "$STRATEGY" "$ADMIN_ID" -- set_vault --vault "$VAULT" --allowed true >/dev/null
  fi
}

contracts() {
  [[ "$(state_get stress_seeded)" == true ]] || die "run ./setup.sh pools first"
  (cd "$ROOT" && stellar contract build --package aquarius_lp_strategy >/dev/null 2>&1 && stellar contract build --package exit_cooldown >/dev/null 2>&1)
  STRATEGY_WASM="$ROOT/target/wasm32v1-none/release/aquarius_lp_strategy.wasm"
  GATE_WASM="$ROOT/target/wasm32v1-none/release/exit_cooldown.wasm"
  state_set strategy_wasm_sha256 "$(shasum -a 256 "$STRATEGY_WASM" | cut -d' ' -f1)"
  state_set gate_wasm_sha256 "$(shasum -a 256 "$GATE_WASM" | cut -d' ' -f1)"
  state_set cooldown_seconds "$(cooldown)"

  if [[ -z "$(state_get stress_feed)" ]]; then
    log "deploying our own Reflector feed for the stress market"
    local feed; feed="$(retry stellar contract deploy --wasm "$EXT/reflector_oracle.wasm" --source-account "$ADMIN_ID" --network "$NET" | tail -1)"
    inv "$feed" "$ADMIN_ID" -- config --config "$(printf '{"admin":"%s","assets":[{"Other":"TUSDC"},{"Other":"TVOL"}],"base_asset":{"Other":"USD"},"decimals":14,"period":86400000,"resolution":300000}' "$A")" >/dev/null
    state_set stress_feed "$feed"; state_set stress_price "$ORACLE_ONE"
  fi
  "$HERE/aquarius-lp/demo.sh" price "$(state_get stress_price)" >/dev/null

  local reward none='"void"'
  reward="$(printf '{"map":[{"key":{"symbol":"pool"},"val":{"address":"%s"}},{"key":{"symbol":"token"},"val":{"address":"%s"}}]}' "$AQUA_XLM_POOL" "$AQUA")"
  #               market vault name         symbol  strategy name           cap               slip dev exit reward   max price age
  deploy_strategy xlm    "Aquarius XLM LP"  STAXLM  "Aquarius XLM/TUSDC LP"   "$(amt 100000)"  200 200 150 "$reward" 900
  deploy_strategy usdc   "Aquarius USDC LP" STAUSD  "Aquarius TUSDC/TUSDT LP" "$(amt 1000000)" 50  100 30  "$none"   900
  deploy_strategy stress "Aquarius Stress"  STASTR  "Aquarius TUSDC/TVOL LP"  "$(amt 1000000)" 200 200 150 "$none"   600
}

case "${1:-}" in
  pools) pools ;;
  contracts) contracts ;;
  *) sed -n 2,10p "$0"; exit 1 ;;
esac
log "done"; jq . "$STATE"
