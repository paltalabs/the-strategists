# the-strategists

Public repo (MIT). Soroban strategy contracts for DeFindex vaults, one per directory under
`contracts/`, plus a testnet demo dApp in `app/`.

- Read `docs/grants/tranche-1.md` first: it maps each Tranche 1 deliverable to its evidence and holds
  the design decisions.
- Each strategy has `docs/strategies/<name>/` (architecture, economic design, threat model).
  Change the doc in the same commit as the code.
- Keep it self-contained: code, comments and docs reference no other repository.
- `cargo test` at the root runs every suite under `contracts/`; integration tests load wasm from
  `external-contracts/`. The helper contracts in `testnet/` are outside the workspace: test the faucet
  from `testnet/faucet`.
