# permissioned-erc20-demo

A small two-part demo of a compliance-style token and the off-chain indexing that keeps a balance view in sync with it.

## What it does

**1. `PermissionedToken` (Solidity / Foundry)** — an ERC-20 whose transfers are restricted to an on-chain allowlist. It extends OpenZeppelin's `ERC20` and `Ownable`, and enforces the rule in a single `_update` override so every path (`transfer`, `transferFrom`, `mint`, `burn`) goes through the same check. Only the owner can manage the allowlist or mint, and tokens can only be sent to allowlisted addresses.

**2. `indexer` (Rust / alloy)** — reads the token's `Transfer` events over JSON-RPC, replays them to rebuild every holder's balance off-chain, then reconciles that replay against the on-chain `balanceOf`. If it misses events (a skipped block range), `reconcile` reports the drift — the basic building block of a "keep an off-chain database consistent with the chain" pipeline.

## Layout

```
src/PermissionedToken.sol     the token
test/PermissionedToken.t.sol  forge tests
indexer/
  src/decode.rs               raw Transfer log -> typed event
  src/balances.rs             balance replay + reconcile
  src/main.rs                 live runner (fetch logs, replay, reconcile)
  tests/indexer.rs            unit tests
scripts/demo.sh               end-to-end demo on a local anvil node
```

## Requirements

- [Foundry](https://book.getfoundry.sh/) (`forge`, `anvil`, `cast`)
- Rust (stable)
- `jq` (used by the demo script)

## Run

Contract tests:
```
forge test
```

Indexer tests:
```
cd indexer && cargo test
```

End-to-end demo (two terminals):
```
# terminal A
anvil

# terminal B
./scripts/demo.sh
```
The script deploys the token, allowlists two accounts, mints and transfers, then runs the indexer twice: once over the full history (balances reconcile) and once capped before the transfer block (drift is detected).

Run the indexer directly against an already-deployed token:
```
cd indexer
cargo run -- <TOKEN_ADDRESS>                 # full index
cargo run -- <TOKEN_ADDRESS> --to-block <N>  # stop early, simulate a gap
```

## Notes

- The allowlist check lives in `_update` rather than `transfer` so that `transferFrom`, `mint`, and `burn` can't bypass it. Minting and burning are recognised by the zero-address sentinel (`from == 0x0` is a mint, `to == 0x0` is a burn) and are not blocked by the recipient check.
- `decode_transfer` matches a log by its first topic (`keccak256("Transfer(address,address,uint256)")`), reads the indexed `from`/`to` from topics, and the non-indexed `value` from the data payload.
- Everything runs locally against `anvil`; no testnet or faucet needed.
