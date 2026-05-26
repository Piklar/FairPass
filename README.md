# 🎫 FairPass

> An anti-scalping and ticket authentication protocol tailored for the Southeast Asian concert market.

---

## 📌 Project Overview

### The Problem
* **Who & Where:** Music fans across Southeast Asia (e.g., students and young concertgoers in Manila).
* **The Friction:** Rampant ticket scams on social media involving duplicate PDFs and predatory scalping networks driving prices to exorbitant premiums.
* **The Consequence:** Fans lose their hard-earned savings to bad actors and are denied entry at the venue gate due to non-verifiable digital assets.

### The Solution
**FairPass** issues authentic event tickets as native Stellar tokens. By leveraging a custom Soroban smart contract, the platform mechanically enforces a strict secondary-market price cap (e.g., maximum 10% markup) and executes atomic swaps for USDC. This structure completely eradicates fake tickets and strips away the financial incentive for scalper syndicates.

* **Timeline:** Bootcamp Hackathon Project (MVP built in 48 hours)
* **Vision & Purpose:** To eliminate ticketing fraud and price-gouging in local event economies by providing transparent, immutable financial coordination that protects the everyday consumer.

---

## 🛠️ Stellar Integration

FairPass utilizes a lean, hyper-focused selection of Stellar's core features to maintain low transaction fees and high throughput:

* **Soroban Smart Contracts (Rust):** Handles secure escrow logic, price cap validation, and atomic peer-to-peer swaps.
* **Custom Assets:** Unique, non-replicable Stellar tokens representing authentic concert tickets.
* **USDC Token Transfers:** Trustless, stable payment settlement directly between fans.

---

## 🚀 Getting Started

### Prerequisites

Ensure you have the following dependencies installed in your environment:

* **Rust:** Latest stable version
* **Soroban CLI:** `v20.x.x` (or matching network version)
* **Wasm Target:** Add via `rustup target add wasm32-unknown-unknown`

### How to Build

Compile the smart contract into a deployment-ready WebAssembly (`.wasm`) binary:

```bash
soroban contract build

### How to Test
Run the comprehensive test suite to verify price caps and atomic swaps:
cargo test

### How to Deploy to Testnet
Deploy the built .wasm file to the Stellar Testnet:
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/fair_pass.wasm \
  --source <YOUR_FUNDED_SECRET_KEY> \
  --network testnet

### Sample CLI Invocation
List an authentic ticket for 50 USDC:
soroban contract invoke \
  --id <DEPLOYED_CONTRACT_ID> \
  --source <SELLER_SECRET_KEY> \
  --network testnet \
  -- \
  list_ticket \
  --seller <SELLER_ADDRESS> \
  --price 50

### License
MIT

Contract ID: CAKHP4TMTTWPFBKCX7IWF2PBIC63W3W6WY6L3UFLSNCGENKQEVZEGCRV

Screenshots:
![alt text](image.png)