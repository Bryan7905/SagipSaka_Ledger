# SagipSaka Ledger

An automated supply-chain procurement escrow system providing instant logistics advances for smallholder Philippine farming cooperatives.

## Problem & Solution
Agricultural cooperatives under the Philippine *Sagip Saka Act* benefit from direct-to-government crop supply opportunities. However, bureaucratic payment timelines typically cause 60-day delays. This cash flow pressure forces rural rice farmers to rely on informal high-interest lenders to cover immediate transport and post-harvest drying costs. **SagipSaka Ledger** utilizes Soroban smart contracts to lock government crop procurement balances securely in on-chain escrows. This enables farming cooperatives to instantly route up to 20% of the contract value directly to whitelisted fuel and fertilizer suppliers, removing cash flow roadblocks during harvest season.

## Timeline
* **Day 1:** Write core procurement validation state parameters and run local verification tests.
* **Day 2:** Map front-end state monitors to track contract purchase orders.
* **Day 3:** Connect Freighter wallet configurations and perform a mock LGU-to-Cooperative delivery settlement demo.

## Stellar Features Used
* Stellar Fixed-Asset Protocols (USDC Settlement Infrastructure)
* Soroban Escrow State Anchors (Milestone financial distribution controls)

## Prerequisites
* Rust `v1.75.0` or higher
* Soroban CLI `v20.0.0` or higher

## How to Build
```bash
soroban contract build
```

## Contract Details
Contract ID: CCSHP6GEIBAVBXY6VXMTAG4I6YINITC5XQRZHQFQBHXOPKD6ULWDLCMO
https://stellar.expert/explorer/testnet/contract/CCSHP6GEIBAVBXY6VXMTAG4I6YINITC5XQRZHQFQBHXOPKD6ULWDLCMO

## Preview
![SagipSaka Ledger screenshot](image-1.png)
