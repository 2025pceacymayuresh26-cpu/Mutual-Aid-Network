# Mutual Aid Pool – Soroban Smart Contract

## 📌 Project Description

This project is a decentralized mutual aid pool built using Soroban smart contracts on the Stellar network. It allows a group of members to contribute funds into a shared pool, which can then be accessed by members during times of need.

The goal is to create a transparent, community-driven financial safety net without relying on centralized institutions.

---

## ⚙️ What It Does

- Members can contribute funds to a shared pool
- Contributions are tracked per member
- Members can request payouts when they need financial support
- The contract ensures that:
  - Only available funds can be withdrawn
  - Members cannot have multiple active claims at once
- Pool balance is publicly viewable

---

## ✨ Features

### 👥 Membership Tracking
- Keeps record of each member’s total contributions
- Tracks whether a member currently has an active claim

### 💰 Contribution System
- Members can deposit funds into the pool
- Pool balance increases with each contribution

### 🆘 Payout Requests
- Members can request funds from the pool
- Prevents duplicate or overlapping claims

### 🔒 Basic Safeguards
- Ensures sufficient pool balance before payouts
- Requires authentication for all state-changing actions

### 📊 Transparency
- Public function to check total pool balance
- On-chain storage ensures auditability

---

## 🚧 Future Improvements

- Token integration (e.g., Stellar asset transfers)
- Voting mechanism for approving payouts
- Claim validation logic (proof of need)
- Time-based contribution requirements
- DAO governance model
- Multi-signature approval for payouts

---

## 🛠 Tech Stack

- Rust
- Soroban SDK (Stellar Smart Contracts)

---

## 📜 License

MIT License


Wallet address: GCQFF744IY2QVECGQUYEU5OP5XQYLJDGKLBSIB7TBGLGWL4TZSFYHLYN

contract address: CDC6DUTSPGEIU27J5HST3KMWNTAHC7RBAMRVEI36R7RJA2NGHFW4MAM2

https://stellar.expert/explorer/testnet/contract/CDC6DUTSPGEIU27J5HST3KMWNTAHC7RBAMRVEI36R7RJA2NGHFW4MAM2

<img width="1909" height="903" alt="image" src="https://github.com/user-attachments/assets/a396182e-c36a-461a-a51e-b34f0c7e48b7" />
