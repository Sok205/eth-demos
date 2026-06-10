#!/usr/bin/env bash
# End-to-end demo. Requires a local anvil running in another terminal:
#   anvil
# Then from the repo root:
#   ./scripts/demo.sh
#
# Deploys PermissionedToken, allowlists two accounts, mints + transfers, then
# runs the indexer (a) fully -> reconciles, (b) capped before the transfer
# block -> shows drift (the missed-gap case).
set -euo pipefail

RPC="${RPC_URL:-http://127.0.0.1:8545}"
export RPC_URL="$RPC"   # the indexer binary reads this

# Anvil's well-known dev accounts (deterministic, test-only keys).
OWNER_KEY=0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80
ALICE=0x70997970C51812dc3A010C7d01b50e0d17dc79C8
ALICE_KEY=0x59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d
BOB=0x3C44CdDdB6a900fa2b585dd299e03d12FA4293BC

cd "$(dirname "$0")/.."  # repo root

echo "Deploying PermissionedToken..."
# Note: --json must come BEFORE --constructor-args (the latter is variadic and
# would otherwise swallow --json as a third constructor argument).
TOKEN=$(forge create @shared/PermissionedToken.sol:PermissionedToken \
  --rpc-url "$RPC" --private-key "$OWNER_KEY" --broadcast --json \
  --constructor-args "UBS Money Market" "uMINT" | jq -r .deployedTo)
echo "Token deployed at: $TOKEN"

echo "Allowlisting Alice and Bob, minting 1000 to Alice..."
cast send "$TOKEN" "addToAllowlist(address)" "$ALICE" --rpc-url "$RPC" --private-key "$OWNER_KEY" >/dev/null
cast send "$TOKEN" "addToAllowlist(address)" "$BOB"   --rpc-url "$RPC" --private-key "$OWNER_KEY" >/dev/null
cast send "$TOKEN" "mint(address,uint256)" "$ALICE" 1000000000000000000000 \
  --rpc-url "$RPC" --private-key "$OWNER_KEY" >/dev/null

BEFORE_TRANSFER=$(cast block-number --rpc-url "$RPC")

echo "Transferring 250 Alice -> Bob..."
cast send "$TOKEN" "transfer(address,uint256)" "$BOB" 250000000000000000000 \
  --rpc-url "$RPC" --private-key "$ALICE_KEY" >/dev/null

echo
echo "=== Full index (expect: reconciled) ==="
( cd indexer && cargo run --quiet -- "$TOKEN" )

echo
echo "=== Capped at block $BEFORE_TRANSFER, before the transfer (expect: drift) ==="
( cd indexer && cargo run --quiet -- "$TOKEN" --to-block "$BEFORE_TRANSFER" )
