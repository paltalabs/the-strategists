#!/usr/bin/env bash
# Shared by the Aquarius LP scripts. Source it, don't run it.
_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
STATE="$_root/testnet.aquarius-lp.json"
LOG="${LOG:-$_root/demo/aquarius-lp/run-log.md}"
source "$_root/testnet/_env.sh"

# Aquarius's own testnet deployment and Reflector's live testnet feed of exchange prices (USD).
readonly AQUA_ROUTER="CBCFTQSPDBAIZ6R6PJQKSQWKNKWH2QIV3I4J72SHWBIK3ADRRAM5A6GD"
readonly AQUA_ISSUER="GAHPYWLK6YRN7CVYZOO4H3VDRZ7PVF5UJGLZCSPAEIKJE2XSWF5LAGER"
readonly AQUA="CDNVQW44C3HALYNVQ4SOBXY5EWYTGVYXX6JPESOLQDABJI5FC5LTRRUE"
readonly AQUA_XLM_POOL="CCSXYUVLYALKJGIIYMGYLZI447VS6TDWFTVDL43B4IKK2WERHLWUVCRC"
readonly FEED="CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63"
readonly XLM="CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC"

amt() { python3 -I -c 'import sys,decimal; print(int(decimal.Decimal(sys.argv[1])*10**7))' "$1"; }
fmt() { python3 -I -c 'import sys,decimal; print(f"{decimal.Decimal(sys.argv[1].strip(chr(34)))/10**7:,.7f}")' "$1"; }
bal() { view "$1" -- balance --id "$2" | tr -d '"'; }
# usd <asset name> [feed]   the feed's current price, 14 decimals
usd() { view "${2:-$FEED}" -- lastprice --asset "{\"Other\":\"$1\"}" | jq -r .price; }

# Per market: strategy state key, pool key, asset and pair token keys, asset and pair feed names.
market() {
  M="$1"
  case "$M" in
    xlm)    A_KEY=xlm;  B_KEY=usdc; A_NAME=XLM;   B_NAME=USDC; M_FEED="$FEED"; A_SYM=XLM ;;
    usdc)   A_KEY=usdc; B_KEY=usdt; A_NAME=USDC;  B_NAME=USDT; M_FEED="$FEED"; A_SYM=TUSDC ;;
    stress) A_KEY=usdc; B_KEY=tvol; A_NAME=TUSDC; B_NAME=TVOL; M_FEED="$(state_get stress_feed)"; A_SYM=TUSDC ;;
    *) die "unknown market $M: use xlm, usdc or stress" ;;
  esac
  A_TOK="$(state_get "$A_KEY")"; B_TOK="$(state_get "$B_KEY")"
  POOL="$(state_get "${M}_pool")"; STRATEGY="$(state_get "${M}_strategy")"
  VAULT="$(state_get "${M}_vault")"; GATE="$(state_get "${M}_gate")"
}
# Position of a token in a pool. Aquarius sorts tokens by contract id.
idx() { view "$1" -- get_tokens | jq --arg t "$2" 'index($t)'; }

# tx <description> <contract> <signer> -- <fn> [args...]   submits, records hash and result
tx() {
  local desc="$1" id="$2" src="$3"; shift 3
  local err out hash
  err="$(mktemp)"
  out="$(retry stellar contract invoke --id "$id" --source-account "$src" --network "$NET" "$@" 2>"$err")" || { cat "$err" >&2; rm -f "$err"; die "$desc failed"; }
  hash="$(grep -oE '[0-9a-f]{64}' "$err" | head -1 || true)"
  rm -f "$err"
  log_row "$desc" "$(echo "$out" | tr -d '\n' | cut -c1-90)" "$hash"
  echo "$desc → $out (tx $hash)"
}

log_row() { # <description> <result> <hash|empty>
  [[ -s "$LOG" ]] || record "| Time (UTC) | Step | Result | Transaction |"$'\n'"|---|---|---|---|"
  local link="read only"; [[ "$1" == \*\** ]] && link=""; [[ -n "$3" ]] && link="[${3:0:8}…](https://stellar.expert/explorer/testnet/tx/$3)"
  record "| $(date -u '+%Y-%m-%d %H:%M') | $1 | \`$2\` | $link |"
}
