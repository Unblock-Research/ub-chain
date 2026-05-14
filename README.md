# UB Chain

Custom Layer-1 blockchain for the Unblock Research ecosystem.

Built in Rust with Cerberus-derived BFT consensus, Sui Move VM integration, and research-optimized execution.

## Crates

- `ub-types` — Core blockchain types (blocks, transactions, objects)
- `ub-crypto` — Ed25519, Blake3, Merkle trees
- `ub-store` — RocksDB state storage
- `ub-network` — P2P networking (libp2p)
- `ub-consensus` — Single-shard BFT consensus (MVP)
- `ub-execution` — Transaction execution engine
- `ub-rpc` — JSON-RPC server
- `ub-node` — Full node binary

## Quick Start

```bash
cargo build
cargo run -p ub-node -- init
cargo run -p ub-node -- run
```
