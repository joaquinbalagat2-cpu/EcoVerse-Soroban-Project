# EcoVerse Land Registry

> **Claim, own, and trade land zones on Nova Terra — governed by blockchain, priced by AI.**

---

## Project Description

In 2157, humanity escapes a dying Earth aboard the Global Restoration Initiative's EcoVerse program. Nova Terra is humanity's second chance — a procedurally generated planet where every forest, desert, and wetland is a finite, ownable resource zone.

The **Land Registry** is the on-chain backbone of EcoVerse's economy. Every zone on Nova Terra is represented by a Soroban smart contract entry: tamper-proof, transferable, and staked with real credits. No developer can secretly reassign land. No invisible hand sets prices. Instead, an AI supply-demand oracle (powered by Claude) reads the current biome distribution, cross-references SDG sustainability targets, and writes a fair market price to the chain — in real time.

This is not a game mechanic. It is a governance primitive.

---

## Project Vision

Most blockchain land games are speculation engines. EcoVerse inverts the incentive: land is worth more when its biome is *preserved*, not strip-mined. The AI oracle enforces this by raising prices when biodiversity is threatened and lowering them when the ecosystem is healthy — aligning profit with the planet.

The long-term vision is a fully player-governed planet where:
- Land zone yields are linked to environmental health metrics
- Carbon credits are earned by preserving Forest and Wetland zones
- DAOs vote on protected biome reserves using the same governance contracts
- Every economic decision is permanently auditable on Stellar

---

## Key Features

| Feature | Description |
|---|---|
| **Zone Claiming** | Stake credits to claim an unclaimed zone with a chosen biome |
| **Ownership Transfer** | Transfer any zone you own to another citizen's address |
| **AI Price Oracle** | Claude analyses economy snapshot → recommends market price → writes to chain |
| **SDG Alerts** | AI flags biodiversity risks (deforestation, monoculture) in real time |
| **World Dashboard** | Live count of claimed zones, current market price, zone explorer |

---

## Deployed Contract Details

| Field | Value |
|---|---|
| **Network** | Testnet |
| **Contract ID** | `C…` (pending — deploy in IDE as described below) |
| **Contract crate** | `contracts/land_registry` |
| **MVP functions** | `initialize`, `claim_zone`, `transfer_zone`, `update_price`, `get_zone`, `get_price`, `zone_count` |
| **Explorer** | https://stellar.expert/explorer/testnet/contract/{ID} |
| **Last deployed** | Pending |

---

## Architecture

```
┌─────────────────────────────────────────────────────┐
│                  React Frontend                      │
│  App.tsx ──► sorobanClient.ts ──► Soroban RPC        │
│     │              │                    │            │
│     ▼              ▼                    ▼            │
│  wallet.ts    simulate()         invokeWrite()       │
│  (Freighter)  get_price()        claim_zone()        │
│               zone_count()       transfer_zone()     │
│               get_zone()         update_price()      │
│     │                                               │
│     ▼                                               │
│  aiForecaster.ts ──► Claude API (claude-sonnet-4-6) │
│     └─────► EconomySnapshot ──► ForecastResult      │
│             └─────────────────► update_price() ─────┤
└─────────────────────────────────────────────────────┘
                        │
              ┌─────────▼──────────┐
              │  contracts/        │
              │  land_registry/    │
              │  src/lib.rs        │
              │                    │
              │  initialize()      │
              │  claim_zone()      │
              │  transfer_zone()   │
              │  update_price()    │
              │  get_zone()        │
              │  get_price()       │
              │  zone_count()      │
              └────────────────────┘
```

---

## MVP Demo Script (2 minutes)

**Step 1 — Deploy (30 s)**
1. Open Soroban IDE → Create project → paste these files (or use Fullstack panel).
2. Deploy panel → select `contracts/land_registry` → **Build Contract** → **Deploy** (Freighter, testnet).
3. Copy the `C…` contract address → **Save to .env** (IDE injects `VITE_CONTRACT_ID`).

**Step 2 — Initialize (10 s)**
4. Open a terminal or the IDE CLI:
   ```bash
   stellar contract invoke \
     --id $CONTRACT_ID \
     --source <your-secret-key> \
     --network testnet \
     -- initialize --base_price 100
   ```

**Step 3 — Preview UI (60 s)**
5. Fullstack panel → **Rebuild Preview** → **Connect Freighter** (testnet wallet).
6. Stats show: **0 zones claimed, price 100 cr**.
7. Pick Zone ID `5`, Biome `Forest`, Stake `150` → click **🌱 Claim Zone** → sign in Freighter.
8. Zone #5 appears in Claimed Zones list. Zone count increments to `1`.
9. Click **✦ Run AI Forecast** → Claude analyses the single Forest zone → recommends price (e.g. `120`) with rationale.
10. Price on-chain updates. Stats refresh. SDG Alert may appear if biome diversity is low.

**Step 4 — Transfer (20 s)**
11. Enter Zone ID `5` + a second testnet address → **Transfer Ownership** → sign.
12. Zone #5 now shows the new owner address.

---

## 30-Second Pitch

> "Nova Terra is humanity's second planet — and every piece of land on it is owned on-chain. EcoVerse Land Registry lets players claim, stake, and trade finite biome zones using Soroban smart contracts on Stellar. No developer can secretly reassign your land. Prices aren't hardcoded — they're set by an AI oracle that reads the entire planetary economy and writes a fair market rate to the chain. If players over-mine Forest zones, the AI raises timber prices and flags a biodiversity risk. If the ecosystem is healthy, prices drop and new citizens can afford to join. It's a living economy governed by code, AI, and community — not a server admin."

---

## UI Screenshots

*(Deploy and run locally or in IDE Preview to see the full UI)*

**Screenshot 1 — World Dashboard**
```
┌──────────────────────────────────────────┐
│ 🌍 EcoVerse — Nova Terra Land Registry  │
│ Blockchain-owned land zones · AI oracle  │
├──────────────────────────────────────────┤
│ ● GBXXX…YYYYYY           [Connected]    │
│                                          │
│  [12 Zones] [150 cr Price] [12 Loaded]  │
└──────────────────────────────────────────┘
```

**Screenshot 2 — Claim Form**
```
┌─────────────────────────────────┐
│ ⛏ Claim a Land Zone            │
│ Zone ID: [5]  Biome: [Forest]   │
│ Resource: Timber (auto)         │
│ Stake: [150]                    │
│ [🌱 Claim Zone]  [↺ Refresh]   │
└─────────────────────────────────┘
```

**Screenshot 3 — AI Oracle Panel**
```
┌─────────────────────────────────┐
│ 🤖 AI Supply-Demand Oracle     │
│ [✦ Run AI Forecast]            │
│                                 │
│  120                            │
│  credits per resource unit      │
│  Forest biome is dominant —    │
│  timber supply is high, prices  │
│  moderate. Diversify biomes.   │
│                                 │
│  ⚠ SDG Alert: High Forest      │
│  concentration risks monoculture│
└─────────────────────────────────┘
```

---

## Stellar Features Used

- **Soroban smart contracts** — land zone storage, ownership auth, price management
- **XLM / testnet credits** — transaction fees; USDC in production for staking
- **Persistent instance storage** — zone data survives ledger TTL extension
- **`require_auth()`** — owner-gated zone claiming and transfers
- **Testnet RPC** — `https://soroban-testnet.stellar.org`

---

## Future Scope

- **Carbon credits tokenized** as Stellar custom assets — earned by preserving Forest/Wetland zones
- **Built-in DEX** integration — trade zone shares via Stellar's native order book
- **DAO governance** — citizens vote on protected biome reserves using a companion contract
- **Cross-zone supply chains** — manufacturers must own adjacent resource zones
- **USDC staking** — replace credit demo amounts with real USDC via Circle anchor

---

## Setup Guide

### Option A — Soroban IDE (recommended for hackathon demo)

1. Go to [Soroban IDE](https://ide.stellar.org) → **New Project** → **Fullstack**
2. Replace generated files with the contents of this repo
3. **Deploy panel** → select `contracts/land_registry` → **Build Contract** → **Deploy**
4. Copy the `C…` contract ID → **Save to .env** or paste into `VITE_CONTRACT_ID`
5. **Fullstack / Preview** → **Rebuild** → Connect Freighter (testnet) → run demo

### Option B — Local Development

**Prerequisites**
- Rust 1.84+
- Stellar CLI (`cargo install --locked stellar-cli@22`)
- Node.js 20+
- Freighter browser extension (testnet mode)

**Build contract**
```bash
stellar contract build --manifest-path contracts/land_registry/Cargo.toml
```

**Test contract**
```bash
cargo test --manifest-path contracts/land_registry/Cargo.toml
```

**Deploy to testnet**
```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/land_registry.wasm \
  --source <your-secret-key> \
  --network testnet
```

**Initialize**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-secret-key> \
  --network testnet \
  -- initialize --base_price 100
```

**Claim a zone**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-secret-key> \
  --network testnet \
  -- claim_zone \
    --owner <G_ADDRESS> \
    --zone_id 5 \
    --biome Forest \
    --resource_type Timber \
    --staked_amount 150
```

**Run frontend**
```bash
cd frontend
cp .env.example .env
# Edit .env: VITE_CONTRACT_ID=<C_ADDRESS>
npm install
npm run dev
```

---

## SDG Alignment

| SDG | How EcoVerse addresses it |
|---|---|
| 13 — Climate Action | Carbon cost of zone biome choices; AI penalises fossil-heavy economies |
| 15 — Life on Land | Biodiversity tracking via biome distribution; SDG alerts on monoculture |
| 10 — Reduced Inequalities | Open market entry; AI lowers prices when supply is healthy |
| 17 — Partnerships | No player can sustain a zone economy alone — trade routes emerge naturally |

---

## License

MIT

---

## Team / Authors

EcoVerse — built for the Stellar Hackathon 2026.



## Deployed Contract

| Field | Value |
|-------|-------|
| Contract ID | `CB2CFIOEWGA4MARUY2YTVDS7VMEXF2LDGMFXMONJAIWPR3QOEXMCYRZY` |
| Network | testnet |
| Explorer | [View on stellar.expert](https://stellar.expert/explorer/testnet/contract/CB2CFIOEWGA4MARUY2YTVDS7VMEXF2LDGMFXMONJAIWPR3QOEXMCYRZY) |
| Deploy Tx | [View transaction](https://stellar.expert/explorer/testnet/tx/47eb14575c61aecacd66252775609e149fd70bd77706121c2ea18e79844b0f23) |
| Deployed | 2026-06-26 08:04:13 UTC |
| Wallet | freighter (`GDZL…N4JF`) |

![Explorer.png](./assets/Explorer.png)# Stellar Notes DApp
