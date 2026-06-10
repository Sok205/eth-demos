# eth-demos

A small monorepo of Ethereum learning demos. Each project pairs a Solidity
contract (Foundry) with a Rust indexer (alloy) that reads the contract's events
over JSON-RPC and rebuilds an off-chain view, then reconciles it against
on-chain truth. The projects share a permissioned-token building block and a
common indexer core.

## Projects

### `projects/01-permissioned-token`
A permissioned ERC-20 whose transfers are restricted to an on-chain allowlist,
and an indexer that replays its `Transfer` events to rebuild every holder's
balance off-chain and reconcile it against `balanceOf`. If a block range is
missed, reconciliation reports the drift — the basic building block of a
"keep an off-chain database consistent with the chain" pipeline.

### `projects/02-dvp-settlement`
Atomic delivery-vs-payment settlement between two permissioned tokens. A
`Settlement` contract swaps two tokens in a single transaction (if either leg
fails, the whole thing reverts), with a `propose` / `accept` / `cancel` trade
lifecycle on top. It emits lifecycle events, and the indexer decodes them and
folds them into each trade's off-chain state — in addition to reconciling both
token legs' balances.

## Shared building blocks

- **`shared/contracts/PermissionedToken.sol`** — the allowlist-gated ERC-20,
  used directly by project 01 and instantiated twice (the two legs) by project 02.
- **`crates/indexer-core`** — the reusable indexer pieces: event decoding,
  off-chain balance replay (`apply`), and reconciliation (`reconcile`).

## Layout

```
lib/                          shared Foundry submodules (OpenZeppelin, forge-std)
shared/contracts/             shared Solidity (PermissionedToken)
crates/indexer-core/          shared Rust: types, decode, balances/reconcile
projects/
  01-permissioned-token/
    test/                     forge tests
    indexer/                  binary -> reconciles balances
    scripts/demo.sh           end-to-end demo on a local anvil
  02-dvp-settlement/
    src/Settlement.sol        atomic settle + trade lifecycle
    test/                     forge tests (settle, lifecycle, events)
    indexer/                  binary -> reconciles both legs + trade state
Cargo.toml                    Rust workspace (core + each project's indexer)
```

Each project is its own Foundry project (own `foundry.toml` / `remappings.txt`,
`libs = ["../../lib"]`, with `@shared/` remapped to the shared contracts). The
Rust side is a single Cargo workspace.

## Requirements

- [Foundry](https://book.getfoundry.sh/) (`forge`, `anvil`, `cast`)
- Rust (stable)
- `jq` (used by the demo scripts)

Clone with submodules:

```
git clone --recursive <url>
# or, after a plain clone:
git submodule update --init
```

## Run

Contract tests (from a project directory):

```
cd projects/01-permissioned-token && forge test
cd projects/02-dvp-settlement     && forge test
```

Rust tests (from the repo root):

```
cargo test --workspace
```

End-to-end demo for project 01 (two terminals):

```
# terminal A
anvil

# terminal B
./projects/01-permissioned-token/scripts/demo.sh
```

Run an indexer directly against deployed contracts:

```
# project 01: reconcile balances
cargo run -p permissioned-token-indexer -- <TOKEN_ADDRESS>

# project 02: reconcile both legs + reconstruct trade lifecycle
cargo run -p dvp-settlement-indexer -- <TOKEN_A> <TOKEN_B> <SETTLEMENT>
```

## Notes

- The allowlist check lives in the token's `_update` override so that
  `transfer`, `transferFrom`, `mint`, and `burn` all route through the same
  gate. Mint/burn are recognised by the zero-address sentinel and are not
  blocked by the recipient check.
- Settlement atomicity comes from letting a failed leg's revert propagate
  uncaught: an EVM transaction commits all-or-nothing, so a revert anywhere
  rolls back every state change in the transaction.
- Indexed vs non-indexed event fields: indexed parameters live in log topics,
  non-indexed parameters in the data blob. The indexers read the ERC-20
  `Transfer` value from data and the settlement `tradeId` from a topic.
- Everything runs locally against `anvil`; no testnet or faucet needed.
