# CIVIC LEDGER 🏛️

> Decentralized civic infrastructure for transparent public project management, quadratic funding, and identity on Stellar.

---

## 🚀 Deployed Smart Contract

| | |
|---|---|
| **Contract ID** | `CD26VRD67WH7WKGPD5CUOE4DDFJ3IO3RXZNWHO2POBIKI3CT5HKP457H` |
| **Network** | Stellar Testnet |
| **Stellar Expert** | [View on Stellar Expert](https://stellar.expert/explorer/testnet/tx/d19b1edccbf64f3f05e1f0fbfcc2104ac35404776a3d83caa6cdf1ab524251a5) |
| **Stellar Lab** | [View on Stellar Lab](https://lab.stellar.org/r/testnet/contract/CD26VRD67WH7WKGPD5CUOE4DDFJ3IO3RXZNWHO2POBIKI3CT5HKP457H) |

### Screenshot of Deployed Contract

![alt text](CIVIC LEGDER SCREENSHOT.png)

---

## 🌐 Live Demo

**Frontend**: [https://cv-rho-steel.vercel.app]

---

## PROJECT OVERVIEW

CivicLedger is a comprehensive civic engagement platform designed to bring transparency and accountability to public works and community initiatives. By leveraging the Stellar network and Soroban smart contracts, CivicLedger transforms how citizens interact with local governance and how community funds are allocated.

Key Features:
1. Public Project Tracking: Real-time monitoring of project milestones, budgets, and proofs of completion.
2. Quadratic Funding (QF): A mathematically fair way to allocate community matching pools based on the number of individual contributors rather than just the total amount donated.
3. Citizen Reporting: Direct reporting of civic issues (infrastructure damage, waste, etc.) with on-chain sentiment analysis and consensus.
4. Decentralized Identity (DID): Verifiable, self-sovereign identity credentials for secure voting and participation.
5. Multi-Sig Dispute Resolution: High-stakes decisions and fund freezes managed through transparent, multi-party on-chain signatures.

---

## The Problem

Modern civic management often suffers from:

1. Opaque Budgeting: Citizens rarely know exactly how or when public funds are being spent.
2. Inefficient Feedback Loops: Reporting a pothole or a broken streetlight involves bureaucratic hurdles with no status tracking.
3. Unfair Funding: Community projects often rely on large donors, leaving small contributors with little say in project priority.

---

## The Solution

CivicLedger moves the entire civic lifecycle onto the Stellar blockchain:

1. Transparency by Default: Every project milestone must be verified and recorded on-chain, making it "Audit-Ready" at all times.
2. Voice to the People: Through Quadratic Funding, a project with 100 people giving $1 receives more matching funds than a project with 1 person giving $100.
3. Trustless Identity: Users manage their own civic reputation and credentials via the DID module, ensuring one-person-one-vote integrity.
4. Community Enforcement: The dispute module allows funds to be frozen and reviewed if project milestones are not met or if fraud is suspected.


---

## Stellar Features Used

1. Soroban Smart Contracts: Powering the core logic for Quadratic Funding, milestone-based escrow, and dispute resolution.
2. Decentralized Identity (DID): Verifiable credentials for secure, one-person-one-vote participation in community funding.
3. Multi-Signature Resolution: High-stakes fund freezes and dispute resolutions managed through transparent multi-party signatures.

---

## Prerequisites

Rust: rustc 1.75.0 or higher

Soroban CLI: soroban 20.0.0 or higher

Stellar Network: Testnet account with configured identity

---

## Project Structure

CivicLedger/
├── contract/
│   ├── src/
│   │   ├── lib.rs        
│   └── Cargo.toml
├── frontend/
│   ├── cv.html           
│   └── ... 
└── README.md

---



