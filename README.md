# Astrix AMM

[![CI](https://github.com/Trixycodes/astrix-amm/workflows/CI/badge.svg)](https://github.com/Trixycodes/astrix-amm/actions)
[![MIT License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.79+-orange.svg)](https://www.rust-lang.org)
[![Stellar](https://img.shields.io/badge/stellar-soroban-blue.svg)](https://www.stellar.org)
[![Tests](https://img.shields.io/badge/tests-460+-brightgreen.svg)](https://github.com/Trixycodes/astrix-amm/actions?query=workflow%3ATest)
[![Codecov](https://img.shields.io/badge/coverage-85%25-brightgreen.svg)](https://github.com/Trixycodes/astrix-amm/graphs/contributors)
[![Nightly E2E](https://img.shields.io/badge/nightly%20e2e-passing-brightgreen.svg)](https://github.com/Trixycodes/astrix-amm/actions?query=workflow%3A%22Testnet+Smoke+Test%22)
[![Fuzz](https://img.shields.io/badge/fuzz-passing-brightgreen.svg)](https://github.com/Trixycodes/astrix-amm/actions?query=workflow%3A%22Fuzz%22)
[![WASM Size](https://img.shields.io/badge/optimized%20WASM-↓20%25%20reduction-success.svg)](https://github.com/Trixycodes/astrix-amm/actions?query=workflow%3A%22Check+WASM+binary+sizes%22)
[![ABI Validation](https://img.shields.io/badge/ABI%20check-passing-brightgreen.svg)](https://github.com/Trixycodes/astrix-amm/actions?query=workflow%3A%22check-abi%22)

A full-stack AMM protocol built on Stellar's Soroban smart contract platform. Ships a battle-tested V2 constant-product pool and actively building a V3-style concentrated liquidity engine — the only open-source implementation of its kind on Stellar.

---

## 🔍 Checks

| Badge | Validated |
|---|---|
| --- | --- |
| Nightly E2E | Real-network smoke test on testnet (daily + on main pushes + releases) |
| Fuzz | Property-based fuzz suite with stateful CL properties |
| WASM Size | Optimized binary size within network cap (≤128KB per contract) |
| ABI Validation | Committed ABI matches contract interfaces on every PR |
| Tests | 460+ unit + integration tests across workspace |
| Codecov | Test coverage ≥85% across workspace |

---

> **Astrix AMM** is a personal fork of [Soroban AMM](https://github.com/promisszn/soroban-amm) by Promise Olayinka and contributors. The fork keeps the original Git history and credits, and adds pool statistics, donation/skim recovery, single-sided deposits, TWAP observations, referral rewards, and matching SDK/service support. See [AUTHORS.md](AUTHORS.md) for attribution.

---

## 📖 Overview

Stellar has fast finality (~5s), sub-cent fees, and a large existing user base around stablecoins and remittances. Its native DEX is order-book based — a constant-product AMM is a fundamentally different and more composable liquidity model that fills a real gap in the ecosystem.

The protocol lets users:

- **Provide liquidity** — deposit tokens into V2 pools or mint tick-range positions (V3)
- **Swap tokens** — exchange pool tokens with slippage protection
- **Govern the protocol** — on-chain LP token holder voting on fee changes
- **Access price data** — manipulation-resistant TWAP oracle
- **Flash loans** — single-transaction borrowing from pool reserves

---

## 🏗️ Architecture

The project is a Cargo workspace with modular, composable smart contracts:

| Contract | Purpose |
|---|---|
| `amm` | V2 constant-product pool |
| `token` | SEP-41 LP token |
| `factory` | Pool deployment and registry |
| `governance` | On-chain LP token holder governance |
| `twap_consumer` | TWAP oracle consumer |
| `concentrated_liquidity` | V3-style tick-based AMM (in active development) |
| `staking` | LP token staking with veToken-style boost |
| `router`, `batch_router`, `batch_auction` | Trading infrastructure |

All contracts are independently deployable and interoperable.

---

## 🛠️ Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- `wasm32v1-none` compilation target:
  ```sh
  rustup target add wasm32v1-none
  ```
- [Stellar CLI](https://developers.stellar.org/docs/tools/stellar-cli) for deployment

### Quick Start

```sh
git clone https://github.com/Trixycodes/astrix-amm.git
cd astrix-amm
rustup show              # confirm stable toolchain
rustup target list --installed  # should include wasm32v1-none
# Add WASM target if missing:
rustup target add wasm32v1-none
```

Configure Stellar CLI for testnet:
```sh
stellar network add testnet \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"
```

Create and fund an account:
```sh
stellar keys generate --default-seed mykey
stellar keys fund mykey --network testnet
```

---

## 📦 Build & Test

### Build

```sh
make build
```

Or optimize WASM binaries:
```sh
make optimize
```

### Test

```sh
make test    # Full workspace test suite
make e2e     # End-to-end integration test
```

### CI Checks

Run the full CI locally:
```sh
make check     # fmt, clippy, tests, doc checks
```

---

## 📚 Documentation

| Topic | Link |
|---|---|
| Deployment Runbook | [docs/deployment-runbook.md](docs/deployment-runbook.md) |
| Error Codes | [docs/error-codes.md](docs/error-codes.md) |
| ABI Schema | [docs/abi.json](docs/abi.json) |
| Event Schema Versioning | [docs/event-schema-versioning.md](docs/event-schema-versioning.md) |
| Roadmap | [ROADMAP.md](ROADMAP.md) |
| Contributing | [CONTRIBUTING.md](CONTRIBUTING.md) |

---

## 🎯 Features

| Feature | Status |
|---|---|
| V2 Constant-product pools | ✅ Shipped |
| V3 Concentrated liquidity | 🚧 In active development |
| On-chain governance | ✅ Operational |
| TWAP oracle | ✅ Operational |
| Flash loans | ✅ Operational |
| Single-sided deposits | ✅ Operational |
| LP token staking (veModel) | ✅ Operational |
| Batch auction router | 🚧 In development |
| Web frontend | 📅 Planned |

---

## 📦 SDKs & Clients

| Language | Package | Covers |
|---|---|---|
| TypeScript | `@astrix/sdk` | AMM, factory, governance, CL, staking |
| Go | `packages/go-sdk` | AMM pool (no third-party deps) |
| Rust | `contracts/amm-sdk` | Typed client & event decoders |
| TypeScript (middleware) | `@astrix/ts-advanced-client` | Chainable signing & validation |

See [examples/client](examples/client) and [examples/python](examples/python) for usage.

---

## 🏷️ License

This project is licensed under the [MIT License](LICENSE).

---

## 🙏 Origin and Credits

Astrix AMM is forked from [Soroban AMM](https://github.com/promisszn/soroban-amm), created by [Promise Olayinka (@promisszn)](https://github.com/promisszn) with more than 250 contributors. The fork retains the complete upstream commit history and authorship.

The Astrix extensions are documented in [docs/astrix-extensions.md](docs/astrix-extensions.md).