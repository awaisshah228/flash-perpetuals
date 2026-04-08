# Flash Trade Perpetuals - Program Architecture

> Program ID: `BWhy44PUFvQ5HjzMGTiW4Esm6eJFT9fpuFhsgSHYZG65`
> IDL Version: v15.2.0

---

## Account Hierarchy

```
Perpetuals (Global Singleton)
│
├── Pool (max 10 per program)
│   ├── Custodies (max 20 per pool)
│   │   └── e.g. USDC, SOL, BTC, USDT...
│   │       ├── Token Account (holds actual tokens)
│   │       ├── Oracle Source (Pyth / Custom / Internal)
│   │       ├── Fee Config (swap, liquidity, position fees)
│   │       ├── Borrow Rate Config (base_rate, slope1/2, optimal_utilization)
│   │       └── Assets Tracking (collateral, owned, locked)
│   │
│   ├── Markets (max 40 per pool)
│   │   └── e.g. SOL-Long, SOL-Short, BTC-Long...
│   │       ├── target_custody → SOL custody
│   │       ├── collateral_custody → USDC custody
│   │       ├── side: Long | Short
│   │       ├── Collective Position (aggregate of all open positions)
│   │       └── Permissions (allow_open, allow_close, allow_size_change)
│   │
│   ├── LP System
│   │   ├── LP Mint (standard LP token)
│   │   ├── Staked LP Vault
│   │   ├── Reward Custody
│   │   └── Compounding Mint (auto-compound variant)
│   │
│   └── Config: max_aum_usd, fee_share_bps, staking tiers
│
├── Position (per user, per market)
│   ├── owner, market, delegate
│   ├── entry_price, size_amount, size_usd
│   ├── collateral_usd, locked_amount, locked_usd
│   ├── cumulative_lock_fee_snapshot
│   └── is_active
│
├── Order (per user, per market)
│   ├── 5x Limit Orders (entry at specific price)
│   ├── 5x Take Profit (exit above price)
│   └── 5x Stop Loss (exit below price)
│
├── FlpStake (per user, per pool)
│   ├── Stake amounts (pending_activation, active, pending_deactivation)
│   └── Reward tracking (snapshot, unclaimed)
│
└── Multisig (admin control)
```

---

## Module Structure

```
src/
├── lib.rs              # Program entry - all 80+ instruction endpoints
├── error.rs            # PerpetualsError enum
├── math.rs             # Checked decimal arithmetic (BPS, USD, RATE precision)
├── state/
│   ├── perpetuals_state.rs   # Global state, token transfer helpers
│   ├── pool.rs               # Pool logic: fees, prices, swaps, PnL
│   ├── custody.rs            # Custody: borrow rates, fee validation, assets
│   ├── market.rs             # Market validation
│   ├── position.rs           # Position mechanics, leverage
│   ├── oracle.rs             # Pyth/Custom oracle price fetching
│   ├── accounts.rs           # Anchor account struct definitions
│   └── types.rs              # Shared types (OraclePrice, Fees, Side, etc.)
└── instructions/
    ├── admin.rs        # 39 functions: init, config, permissions, fees
    ├── trading.rs      # 16 functions: open, close, liquidate, collateral, swaps
    ├── orders.rs       # 9 functions: limit/trigger order CRUD + execution
    ├── liquidity.rs    # 6 functions: add/remove LP, compounding
    ├── staking.rs      # 9 functions: stake/unstake LP and tokens
    ├── getters.rs      # 24 functions: quotes, PnL, prices, liquidation state
    └── migration.rs    # 3 functions: migrate positions, orders, FLP stakes
```

---

## Pool Configuration (PoolConfig.json)

The SDK's `PoolConfig.json` defines the on-chain layout of each pool. It has three sections:

### Tokens

Asset definitions — metadata about each supported token (USDC, SOL, BTC, ETH, JitoSOL, ZEC). Contains mint addresses, decimals, and Pyth oracle price feed IDs. Purely informational with no on-chain accounts.

### Custodies

The vaults that hold actual tokens on-chain. Each custody wraps a token with:

- **`custodyAccount`** — on-chain account storing custody state (fees, utilization, limits)
- **`tokenAccount`** — SPL token account holding deposited funds (the actual vault)
- **`intOracleAddress` / `extOracleAddress`** — oracle accounts for pricing
- **`custodyId`** — index used by markets to reference this custody

When LPs deposit a token, it goes into that custody's token account.

### Markets

Tradeable perpetual contract definitions. Each market defines a position type:

- **`targetCustody`** — the asset being speculated on (e.g. SOL, BTC)
- **`collateralCustody`** — what the trader posts as margin
- **`side`** — `long` or `short`
- **`marketCorrelation`** — `true` = correlated (collateral is same or similar asset, e.g. SOL/JitoSOL), `false` = uncorrelated (collateral is USDC)
- **`maxLev` / `degenMinLev` / `degenMaxLev`** — leverage limits (e.g. 100x normal, up to 500x degen mode)

Each asset typically gets 2-3 markets:

| Market | Target | Collateral | Side  | Correlation |
|--------|--------|------------|-------|-------------|
| 0      | SOL    | SOL        | long  | true        |
| 1      | SOL    | USDC       | short | false       |
| 6      | SOL    | JitoSOL    | long  | true        |

Long positions use the target token (or a correlated token) as collateral. Short positions use USDC.

---

## Core Trading Flow

### 1. Open Position

```
User Wallet                      Program
    │                               │
    ├─ open_position ──────────────►│
    │  (collateral, size, max_price)│
    │                               ├─ Validate permissions (Global → Pool → Market → Custody)
    │                               ├─ Fetch oracle price (Pyth or Custom)
    │                               ├─ Calculate entry_price = oracle ± spread_bps
    │                               ├─ Calculate entry_fee = size_usd × open_fee_bps
    │                               ├─ Transfer collateral: User → Custody Token Account
    │                               ├─ Create/Update Position account
    │                               ├─ Update Market.collective_position (size++, locked++)
    │                               ├─ Update Custody.assets (collateral++, locked++)
    │                               └─ Emit OpenPositionLog
```

### 2. Close Position

```
User / Keeper                    Program
    │                               │
    ├─ close_position ─────────────►│
    │  (size_to_close, min_price)   │
    │                               ├─ Validate ownership + position is_active
    │                               ├─ Fetch oracle price
    │                               ├─ Calculate exit_price = oracle ± spread_bps (wider)
    │                               ├─ Calculate PnL = (exit - entry) × size
    │                               ├─ Calculate fees: exit_fee + borrow_fee
    │                               ├─ close_amount = collateral + profit - loss - fees
    │                               ├─ Transfer tokens: Custody → User
    │                               ├─ Update Position (reduce size or deactivate)
    │                               ├─ Update Market.collective_position (size--, locked--)
    │                               └─ Update Custody.assets
```

### 3. Liquidation

```
Anyone (Liquidator)              Program
    │                               │
    ├─ liquidate ──────────────────►│
    │                               ├─ Fetch oracle price
    │                               ├─ Check maintenance ratio:
    │                               │    collateral / (size + fees) < threshold?
    │                               ├─ If YES: force-close entire position at oracle price
    │                               ├─ Liquidator receives remaining collateral (minus protocol cut)
    │                               ├─ Position.is_active = false
    │                               └─ Update Market + Custody state
```

### 4. Trigger/Limit Order Execution

```
Keeper / Crank                   Program
    │                               │
    ├─ execute_trigger_order ──────►│
    │                               ├─ Fetch oracle price
    │                               ├─ Check trigger condition:
    │                               │    Stop Loss:   oracle <= trigger_price
    │                               │    Take Profit: oracle >= trigger_price
    │                               ├─ If met: close position (partial or full)
    │                               └─ Transfer funds + update all state
    │                               │
    ├─ execute_limit_order ────────►│
    │                               ├─ Check: oracle crosses limit_price
    │                               ├─ Open position using reserved collateral
    │                               └─ Attach any TP/SL from the order
```

---

## Swap + Trading Combos

The program supports atomic multi-step operations for better UX:

| Instruction               | What it does                                              |
|---------------------------|-----------------------------------------------------------|
| `swap`                    | Token A → Token B through the pool                        |
| `swap_and_open`           | Swap any token → collateral token, then open position     |
| `swap_and_add_collateral` | Swap any token → collateral, add to existing position     |
| `close_and_swap`          | Close position, swap payout → desired token               |
| `remove_collateral_and_swap` | Withdraw collateral, swap → desired token              |
| `execute_limit_with_swap` | Execute limit order with token swap                       |
| `execute_trigger_with_swap` | Execute trigger order with token swap                   |

---

## Fee Structure

### Fee Types

```
Position Fees
├── Entry Fee:  size_usd × open_position_fee_bps
├── Exit Fee:   size_usd × close_position_fee_bps
└── Borrow Fee: cumulative interest on locked collateral over time
        │
        └── rate = base_rate + utilization × slope
            (slope1 if utilization < optimal, slope2 if above)

Swap Fees (ratio-based, dynamic)
├── swap_in / swap_out
├── stable_swap_in / stable_swap_out
└── Fee scales between min → target → max based on
    how much the swap moves the custody ratio vs target

Liquidity Fees
├── add_liquidity: min → target → max (ratio-based)
└── remove_liquidity: min → target → max (ratio-based)
```

### Fee Distribution

```
Total Fees Collected
├── protocol_fee_share → Protocol Treasury
└── Remaining
    ├── staking_fee_share_bps → LP Stakers (distributed per stake)
    └── Rest → Pool (increases LP token value)
```

---

## Oracle System

Three oracle types supported per custody:

| Type     | Source            | Usage                                      |
|----------|-------------------|--------------------------------------------|
| `Pyth`   | Pyth Network      | Production price feeds, confidence + EMA    |
| `Custom` | Internal account  | Admin-set prices, supports EMA              |
| `None`   | N/A               | Price = 0 (disabled)                        |

All prices stored as `OraclePrice { price: u64, exponent: i32 }`.

Staleness check: reverts if `now - publish_time > max_price_age_sec`.

---

## Liquidity Provider Flow

```
                    add_liquidity
LP Provider ────────────────────────► Pool
    │                                  │
    │  deposit tokens                  ├─ Calculate LP tokens to mint
    │  receive LP mint                 │   (based on pool AUM / LP supply)
    │                                  ├─ Apply add_liquidity fee
    │                                  └─ Mint LP tokens to provider
    │
    ├── deposit_stake ────────────────► FlpStake Account
    │   (lock LP for staking rewards)     ├─ pending_activation → active (next epoch)
    │                                     └─ Earn: swap fees + position fees
    │
    ├── OR: add_compounding_liquidity ► Compounding Vault
    │   (auto-compound LP + fees)         └─ Mint compounding tokens (value grows)
    │
    ├── compound_fees ────────────────► Reinvest accrued fees into pool
    │
    └── remove_liquidity ◄────────────  Burn LP tokens, receive underlying
```

---

## Migration System

For protocol upgrades that change market/custody structure:

| Instruction                | Purpose                                               |
|----------------------------|-------------------------------------------------------|
| `migrate_market_position`  | Move position from old → new market account           |
| `migrate_market_order`     | Move orders from old → new market account             |
| `migrate_flp`             | Convert legacy FLP stakes → compounding tokens         |

Migration is admin-gated (requires multisig signer).

---

## Precision Constants

| Constant        | Decimals | Power     | Usage                           |
|-----------------|----------|-----------|---------------------------------|
| `BPS_DECIMALS`  | 4        | 10,000    | Basis points (1 bps = 0.01%)   |
| `USD_DECIMALS`  | 6        | 1,000,000 | All USD values                  |
| `PRICE_DECIMALS`| 6        | 1,000,000 | Oracle prices                   |
| `LP_DECIMALS`   | 6        | 1,000,000 | LP token amounts                |
| `RATE_DECIMALS` | 9        | 10^9      | Borrow/interest rates           |

All math uses `checked_decimal_mul` / `checked_decimal_div` for overflow-safe arithmetic.

---

## Permissions (3 Levels)

```
Global (Perpetuals)          Pool/Market Level             Custody Level
├── allow_swap               ├── allow_open_position       ├── allow_open_position
├── allow_add_liquidity      ├── allow_close_position      ├── allow_close_position
├── allow_remove_liquidity   ├── allow_collateral_withdrawal├── allow_collateral_withdrawal
├── allow_open_position      └── allow_size_change         └── allow_size_change
├── allow_close_position
├── allow_liquidation
├── allow_collateral_withdrawal
└── allow_size_change

ALL levels must be TRUE for an operation to proceed.
```

---

## Key Limits

| Parameter              | Value   |
|------------------------|---------|
| Max pools per program  | 10      |
| Max custodies per pool | 20      |
| Max markets per pool   | 40      |
| Limit orders per user/market | 5 |
| Take profit orders     | 5       |
| Stop loss orders       | 5       |
| BPF stack frame limit  | 4096 bytes |

---

## What is a Pool?

A **Pool** is the central liquidity hub in Flash Trade. It holds all deposited assets, manages LP tokens, and serves as the counterparty for every trade on the platform. Think of it as a multi-asset vault that traders borrow from and LPs deposit into.

### Pool's Role

- **Counterparty to all trades:** When a trader opens a long or short, they are effectively borrowing from the pool. Profits come from the pool; losses go back to it.
- **LP token issuer:** The pool mints FLP (Flash Liquidity Provider) tokens representing a pro-rata share of the pool's total AUM. LP price = `pool AUM / FLP supply`.
- **Fee collector:** All swap fees, position fees, and borrow fees flow through the pool before being split between LPs, stakers, and the protocol.
- **Risk manager:** The pool enforces `maxAumUsd` caps, token ratio targets (min/max per custody), and utilization limits to keep the pool balanced.

### Pool Account Fields

```
Pool Account (PDA: seeded by pool name)
│
├── name: string              # Human-readable name (e.g. "Crypto.1")
├── permissions: Permissions  # Global toggles for swap, LP, trading
├── inceptionTime: i64        # Pool creation timestamp
│
├── LP Token System
│   ├── lpMint: PublicKey             # FLP token mint
│   ├── stakedLpVault: PublicKey      # Vault holding staked FLP
│   ├── compoundingMint: PublicKey    # Auto-compounding LP token mint
│   ├── compoundingLpVault: PublicKey # Vault holding compounding FLP
│   ├── lpPrice: u64                 # Current FLP price (USD, 6 decimals)
│   ├── compoundingLpPrice: u64      # Current compounding FLP price
│   ├── minLpPriceUsd: u64           # Floor price protection
│   └── maxLpPriceUsd: u64           # Ceiling price protection
│
├── Custodies & Markets
│   ├── custodies: PublicKey[]  # Array of all custody accounts in this pool
│   ├── markets: PublicKey[]    # Array of all market accounts in this pool
│   ├── ratios: TokenRatios[]   # Target/min/max allocation per custody
│   │   └── { target: u64, min: u64, max: u64 }  # basis points
│   └── uniqueCustodyCount: u8  # Number of distinct custodies
│
├── AUM & Equity
│   ├── maxAumUsd: u64     # Hard cap on total pool value
│   ├── rawAumUsd: u64     # Current total value of all custodies
│   ├── equityUsd: u64     # Pool equity (AUM minus liabilities)
│   └── buffer: u64        # Reserved buffer amount
│
├── Staking
│   ├── totalStaked: StakeStats
│   │   ├── pendingActivation: u64   # Queued for next epoch
│   │   ├── activeAmount: u64        # Currently earning rewards
│   │   ├── pendingDeactivation: u64 # Queued for unstake
│   │   └── deactivatedAmount: u64   # Ready to withdraw
│   ├── stakingFeeShareBps: u64      # % of fees going to stakers
│   └── stakingFeeBoostBps: u64[6]   # Boost tiers (FAF token stakers)
│
├── Compounding
│   ├── compoundingStats: CompoundingStats
│   │   ├── activeAmount: u64      # LP in compounding vault
│   │   ├── totalSupply: u64       # Compounding tokens minted
│   │   ├── rewardSnapshot: u128   # Accumulated rewards
│   │   ├── feeShareBps: u64       # Fee share for compounders
│   │   └── lastCompoundTime: i64  # Last auto-compound timestamp
│
├── Fee Tracking
│   ├── feesObligationUsd: u64     # Owed fees not yet distributed
│   ├── rebateObligationUsd: u64   # Owed referral rebates
│   └── thresholdUsd: u64          # Min threshold to trigger distribution
│
├── Admin
│   ├── oracleAuthority: PublicKey  # Authorized oracle price setter
│   ├── rewardCustody: PublicKey    # Custody used for reward distribution
│   └── vpVolumeFactor: u8         # Volume points multiplier
│
└── PDA Seeds
    ├── bump: u8
    ├── lpMintBump: u8
    ├── stakedLpVaultBump: u8
    ├── compoundingMintBump: u8
    └── compoundingLpVaultBump: u8
```

### Pool in PoolConfig.json

Each pool entry in the config maps the on-chain pool to its off-chain metadata:

```json
{
  "programId": "FLASH6Lo6h3iasJKWDs2F8TkW2UKf3s15C8PMGuVfgBn",
  "poolName": "Crypto.1",
  "poolAddress": "HfF7GCcEc76xubFCHLLXRdYcgRzwjEPdfKWqzRS8Ncog",
  "stakedLpTokenMint": "9Fzv4...",
  "compoundingTokenMint": "NUZ3F...",
  "tokenMint": "FAFxV...",
  "tokens": [...],
  "custodies": [...],
  "markets": [...]
}
```

The pool also references auxiliary programs:
- `perpComposibilityProgramId` — atomic swap+trade combos
- `fbNftRewardProgramId` — NFT-based reward boosts
- `rewardDistributionProgram` — USDC reward payouts to stakers

---

## What is a Custody?

A **Custody** is the on-chain vault for a single token within a pool. Every token the pool supports (USDC, SOL, BTC, ETH, etc.) gets its own custody account. The custody holds the actual tokens, manages oracle pricing, tracks utilization, and enforces fee/leverage parameters.

### Custody's Role

- **Token vault:** Holds the real SPL tokens deposited by LPs and locked as trader collateral.
- **Price oracle manager:** Each custody has both an internal and external oracle account (Pyth). It validates price staleness, confidence, and divergence between the two.
- **Fee calculator:** Custodies define fee parameters per-token — different tokens can have different swap fees, leverage limits, and borrow rates.
- **Utilization tracker:** Tracks how much of the custody's assets are locked by open positions vs. available for withdrawal.

### Custody Account Fields

```
Custody Account (PDA: seeded by pool + mint)
│
├── Identity
│   ├── pool: PublicKey       # Parent pool
│   ├── mint: PublicKey       # Token mint (e.g. SOL mint address)
│   ├── tokenAccount: PublicKey  # SPL Token account holding the actual tokens
│   ├── decimals: u8          # Token decimals (SOL=9, USDC=6, BTC=8)
│   ├── uid: u8               # Unique index within the pool (0=USDC, 1=SOL, etc.)
│   ├── isStable: bool        # Stablecoin flag (affects fee calculation)
│   ├── isVirtual: bool       # Synthetic/virtual token (no real deposits)
│   └── token22: bool         # Uses Token-2022 standard
│
├── Oracle Configuration
│   ├── oracle: OracleParams
│   │   ├── intOracleAccount: PublicKey  # Internal oracle (admin-updated)
│   │   ├── extOracleAccount: PublicKey  # External oracle (Pyth Network)
│   │   ├── oracleType: OracleType      # None | Custom | Pyth
│   │   ├── maxDivergenceBps: u64       # Max allowed price diff between oracles
│   │   ├── maxConfBps: u64             # Max Pyth confidence interval (bps)
│   │   ├── maxPriceAgeSec: u32         # Max staleness for primary oracle
│   │   └── maxBackupAgeSec: u32        # Max staleness for backup oracle
│
├── Pricing / Leverage Limits
│   ├── pricing: PricingParams
│   │   ├── tradeSpreadMin/Max: u64     # Spread applied to entry/exit price
│   │   ├── swapSpread: u64             # Spread for swaps
│   │   ├── minInitLeverage: u32        # Min leverage to open (e.g. 1.1x)
│   │   ├── maxInitLeverage: u32        # Max leverage to open (e.g. 100x)
│   │   ├── maxLeverage: u32            # Absolute max before liquidation
│   │   ├── minInitDegenLeverage: u32   # Degen mode min (e.g. 125x)
│   │   ├── maxInitDegenLeverage: u32   # Degen mode max (e.g. 500x)
│   │   ├── maxDegenLeverage: u32       # Degen absolute max
│   │   ├── minCollateralUsd: u32       # Min collateral to open position
│   │   ├── minDegenCollateralUsd: u32  # Min collateral for degen mode
│   │   ├── maxPositionSizeUsd: u64     # Per-position size cap
│   │   ├── maxExposureUsd: u64         # Total market exposure cap
│   │   ├── maxUtilization: u32         # Max % of custody assets that can be locked
│   │   └── delaySeconds: i64           # Execution delay (MEV protection)
│
├── Fee Configuration
│   ├── fees: Fees
│   │   ├── mode: FeesMode (Fixed | Linear)
│   │   ├── swapIn / swapOut: RatioFees { minFee, targetFee, maxFee }
│   │   ├── stableSwapIn / stableSwapOut: RatioFees
│   │   ├── addLiquidity / removeLiquidity: RatioFees
│   │   ├── openPosition: u64 (flat bps)
│   │   ├── closePosition: u64 (flat bps)
│   │   └── volatility: u64
│   │
│   └── RatioFees explained:
│       Fee varies based on how the action affects custody ratio vs target.
│       Moving toward target → minFee. Moving away → maxFee. At target → targetFee.
│
├── Borrow Rate (Interest on locked collateral)
│   ├── borrowRate: BorrowRateParams
│   │   ├── baseRate: u64              # Floor rate (always charged)
│   │   ├── slope1: u64               # Rate increase below optimal utilization
│   │   ├── slope2: u64               # Rate increase above optimal (steeper)
│   │   └── optimalUtilization: u64   # Inflection point for slope change
│   │
│   └── borrowRateState: BorrowRateState
│       ├── currentRate: u64           # Current per-second borrow rate
│       ├── cumulativeLockFee: u128    # Running sum of all borrow fees
│       └── lastUpdate: i64            # Last rate update timestamp
│
├── Asset Tracking
│   ├── assets: Assets
│   │   ├── collateral: u64   # Tokens deposited by traders as collateral
│   │   ├── owned: u64        # Tokens owned by the pool (LP deposits)
│   │   └── locked: u64       # Tokens locked for open positions (cannot be withdrawn)
│   ├── reservedAmount: u64   # Reserved for pending limit orders
│   └── minReserveUsd: u64    # Minimum reserve the custody must maintain
│
├── Fee Statistics
│   ├── feesStats: FeesStats
│   │   ├── accrued: u128        # Total fees earned (lifetime)
│   │   ├── distributed: u128    # Fees distributed to stakers
│   │   ├── paid: u128           # Fees paid out
│   │   ├── rewardPerLpStaked: u64  # Reward ratio for LP stakers
│   │   └── protocolFee: u64     # Protocol's accumulated cut
│
├── Permissions (per-custody overrides)
│   ├── swap, addLiquidity, removeLiquidity
│   ├── openPosition, closePosition, collateralWithdrawal, sizeChange
│   ├── liquidation, lpStaking, feeDistribution
│   ├── ungatedTrading, feeDiscounts, referralRebates
│   └── distributeRewards: bool
│
└── PDA Seeds
    ├── bump: u8
    └── tokenAccountBump: u8
```

### Custody in PoolConfig.json

```json
{
  "custodyId": 1,
  "custodyAccount": "BjzZ33nMnbXZ7rw3Uy9Uu1W7BDCzzugqkiZoamJHRKF7",
  "tokenAccount": "Hhed3wTHoVoPpnuBntGf236UfowMMAXfxqTLkMyJJENe",
  "symbol": "SOL",
  "mintKey": "So11111111111111111111111111111111111111112",
  "decimals": 9,
  "isStable": false,
  "isVirtual": false,
  "intOracleAddress": "DXqtMo8qRBfHcK11kBnSaCSXkWKk1huMf94R6sAxLHtf",
  "extOracleAddress": "7UVimffxr9ow1uXYxsr4LHAcV58mLzhmwaeKvJ1pjLiE",
  "lazerId": 6,
  "pythTicker": "Crypto.SOL/USD"
}
```

### Current Custodies in Crypto.1 Pool

| ID | Symbol  | Decimals | Stable | Mint |
|----|---------|----------|--------|------|
| 0  | USDC    | 6        | Yes    | `EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v` |
| 1  | SOL     | 9        | No     | `So11111111111111111111111111111111111111112` |
| 2  | BTC     | 8        | No     | `3NZ9JMVBmGAqocybic2c7LQCJScmgsAZ6vQqTDzcqmJh` |
| 3  | ETH     | 8        | No     | `7vfCXTUXx5WJV5JADk17DUJ4ksgau7utNKj4b963voxs` |
| 4  | JitoSOL | 9        | No     | `J1toso1uCk3RLmjorhTtrVwY9HJ7X8V9yYac6Y7kGCPn` |
| 5  | ZEC     | 8        | No     | `A7bdiYdS5GjqGFtxf17ppRHtDKPkkRqbKtR27dxvQXaS` |

---

## What is a Market?

A **Market** defines a specific tradeable pair + direction. It connects a target custody (the asset being traded) with a collateral custody (the asset posted as margin), plus a side (Long or Short). Markets are what users actually trade on.

### Market's Role

- **Trading pair definition:** A market says "you can go Long SOL using SOL as collateral" or "you can go Short BTC using USDC as collateral."
- **Collective position tracking:** Each market maintains an aggregate of all open positions — total size, total locked collateral, average entry price. This is used for exposure limits and pool risk management.
- **Correlation flag:** Markets with `correlation = true` are "correlated" — meaning the target and collateral are the same asset (e.g. SOL-Long collateralized by SOL). This affects PnL calculation since both the position value and collateral value move together.

### How Markets Map to Custodies

```
Long SOL (correlated):
  targetCustody = SOL custody
  collateralCustody = SOL custody     ← same asset, correlation = true
  side = Long

Short SOL:
  targetCustody = SOL custody
  collateralCustody = USDC custody    ← different asset, correlation = false
  side = Short
```

**Key rule:** Longs are typically collateralized by the target asset itself (correlated). Shorts are always collateralized by USDC (uncorrelated).

### Market Account Fields

```
Market Account (PDA: ["market", targetCustody, collateralCustody, side])
│
├── pool: PublicKey               # Parent pool
├── targetCustody: PublicKey      # The asset being traded (e.g. SOL custody)
├── collateralCustody: PublicKey  # The asset used as margin (e.g. USDC custody)
├── side: Side                    # Long (1) or Short (2)
├── correlation: bool             # true if target == collateral asset
│
├── maxPayoffBps: u64             # Maximum profit payout (basis points)
│
├── Collective Position (aggregate of all open positions in this market)
│   ├── openPositions: u64              # Count of active positions
│   ├── updateTime: i64                 # Last update timestamp
│   ├── averageEntryPrice: OraclePrice  # Weighted average entry
│   ├── sizeAmount: u64                 # Total size in tokens
│   ├── sizeUsd: u64                    # Total size in USD
│   ├── lockedAmount: u64               # Total locked collateral (tokens)
│   ├── lockedUsd: u64                  # Total locked collateral (USD)
│   ├── collateralAmount: u64           # Total collateral posted
│   ├── collateralLiabilityUsd: u64     # Total collateral liability
│   ├── unsettledFeeUsd: u64            # Fees owed but not yet collected
│   └── cumulativeLockFeeSnapshot: u128 # Borrow fee accumulator
│
├── Exposure Control
│   └── degenExposureUsd: u64    # Total size in degen mode (tracked separately)
│
├── Permissions (per-market overrides)
│   ├── openPosition: bool
│   ├── closePosition: bool
│   ├── collateralWithdrawal: bool
│   └── sizeChange: bool
│
├── Index References
│   ├── targetCustodyUid: u8     # Custody index for target
│   └── collateralCustodyUid: u8 # Custody index for collateral
│
└── bump: u8                     # PDA bump seed
```

### Market in PoolConfig.json

```json
{
  "marketId": 0,
  "marketCorrelation": true,
  "marketAccount": "3vHoXbUvGhEHFsLUmxyC6VWsbYDreb1zMn9TAp5ijN5K",
  "pool": "HfF7GCcEc76xubFCHLLXRdYcgRzwjEPdfKWqzRS8Ncog",
  "targetCustody": "BjzZ33nMnbXZ7rw3Uy9Uu1W7BDCzzugqkiZoamJHRKF7",
  "collateralCustody": "BjzZ33nMnbXZ7rw3Uy9Uu1W7BDCzzugqkiZoamJHRKF7",
  "side": "long",
  "maxLev": 100,
  "degenMinLev": 125,
  "degenMaxLev": 500,
  "targetCustodyId": 1,
  "collateralCustodyId": 1
}
```

### Current Markets in Crypto.1 Pool

| ID | Pair       | Side  | Correlated | Target Custody | Collateral Custody | Max Lev | Degen Max |
|----|------------|-------|------------|----------------|--------------------|---------|-----------|
| 0  | SOL-Long   | Long  | Yes        | SOL (1)        | SOL (1)            | 100x    | 500x      |
| 1  | SOL-Short  | Short | No         | SOL (1)        | USDC (0)           | 100x    | 500x      |
| 2  | BTC-Long   | Long  | Yes        | BTC (2)        | BTC (2)            | 100x    | 500x      |
| 3  | BTC-Short  | Short | No         | BTC (2)        | USDC (0)           | 100x    | 500x      |
| 4  | ETH-Long   | Long  | Yes        | ETH (3)        | ETH (3)            | 100x    | 500x      |
| 5  | ETH-Short  | Short | No         | ETH (3)        | USDC (0)           | 100x    | 500x      |

---

## How Accounts are Architected (PDA Derivation)

All Flash Trade accounts are **Program Derived Addresses (PDAs)** — deterministic addresses derived from seeds. This means given the inputs, anyone can compute the account address without querying on-chain.

### PDA Seed Map

```
Account Type      Seeds                                          Deterministic?
──────────────────────────────────────────────────────────────────────────────
Perpetuals        ["perpetuals"]                                 Global singleton
Pool              ["pool", pool_name]                            Per pool name
Custody           ["custody", pool, mint]                        Per pool + token
TokenAccount      ["custody_token_account", pool, mint]          Per custody
Market            ["market", target_custody, collat_custody, side]  Per pair+direction
Position          ["position", owner, market]                    Per user + market
Order             ["order", owner, market]                       Per user + market
FlpStake          ["stake", owner, pool]                         Per user + pool
LpMint            ["lp_token_mint", pool]                        Per pool
StakedLpVault     ["staked_lp_token_account", pool]              Per pool
CompoundingMint   ["compounding_token_mint", pool]               Per pool
CompoundingVault  ["compounding_lp_token_account", pool]         Per pool
TransferAuthority ["transfer_authority"]                         Global singleton
```

### Account Derivation in SDK (TypeScript)

```typescript
// Market PDA — given target custody, collateral custody, and side
getMarketPk(targetCustody, collateralCustody, side) {
  return PublicKey.findProgramAddressSync([
    Buffer.from("market"),
    targetCustody.toBuffer(),
    collateralCustody.toBuffer(),
    Buffer.from([side === "long" ? 1 : 2])
  ], programId)[0]
}

// Position PDA — given owner wallet and market account
getPositionFromMarketPk(owner, marketAccount) {
  return PublicKey.findProgramAddressSync([
    Buffer.from("position"),
    owner.toBuffer(),
    marketAccount.toBuffer(),
  ], programId)[0]
}

// Order PDA — given owner wallet and market account
getOrderFromMarketPk(owner, marketAccount) {
  return PublicKey.findProgramAddressSync([
    Buffer.from("order"),
    owner.toBuffer(),
    marketAccount.toBuffer(),
  ], programId)[0]
}
```

### One Position Per Market Per User

A user can only have **one position per market**. The PDA is `["position", owner, market]`, so there's exactly one address. To trade SOL long AND SOL short simultaneously, the user has two separate positions on two separate markets (SOL-Long market and SOL-Short market).

### Account Lifecycle

```
1. Pool Creation (admin)
   └── Creates: Pool account, LP Mint, Staked LP Vault, Compounding Mint/Vault

2. Add Custody (admin)
   └── Creates: Custody account + Token Account (vault) for the token

3. Add Market (admin)
   └── Creates: Market account linking target custody + collateral custody + side

4. User Opens Position
   ├── Creates: Position account (PDA: ["position", user, market])
   ├── Creates: Order account (PDA: ["order", user, market]) — if limit/TP/SL
   └── Transfers: collateral from user wallet → custody token account

5. User Closes Position
   ├── Updates: Position (size → 0, or reduced)
   ├── Transfers: payout from custody token account → user wallet
   └── Position account stays allocated (reused on next open)

6. User Stakes LP
   └── Creates: FlpStake account (PDA: ["stake", user, pool])
```

### Account Relationships Diagram

```
                            ┌─────────────────┐
                            │   Perpetuals     │
                            │  (Global State)  │
                            └────────┬─────────┘
                                     │
                     ┌───────────────┼───────────────┐
                     ▼               ▼               ▼
              ┌──────────┐    ┌──────────┐    ┌──────────┐
              │  Pool 1   │    │  Pool 2   │    │  Pool N   │
              │ "Crypto.1"│    │ "Crypto.2"│    │   ...     │
              └─────┬─────┘    └──────────┘    └──────────┘
                    │
        ┌───────────┼───────────┬──────────────┐
        ▼           ▼           ▼              ▼
   ┌─────────┐ ┌─────────┐ ┌─────────┐  ┌──────────┐
   │Custody 0│ │Custody 1│ │Custody 2│  │Custody N │
   │  USDC   │ │   SOL   │ │   BTC   │  │   ...    │
   │ [vault] │ │ [vault] │ │ [vault] │  │  [vault] │
   └────┬────┘ └────┬────┘ └────┬────┘  └──────────┘
        │           │           │
        │     ┌─────┴─────┐    ┌┴──────────┐
        │     ▼           ▼    ▼            ▼
        │  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐
        │  │Market 0│ │Market 1│ │Market 2│ │Market 3│
        │  │SOL Long│ │SOL Shrt│ │BTC Long│ │BTC Shrt│
        │  │tgt=SOL │ │tgt=SOL │ │tgt=BTC │ │tgt=BTC │
        │  │col=SOL │ │col=USDC│ │col=BTC │ │col=USDC│
        │  └───┬────┘ └───┬────┘ └───┬────┘ └───┬────┘
        │      │           │         │           │
        │      ▼           ▼         ▼           ▼
        │  ┌────────────────────────────────────────┐
        │  │     Per-User Accounts (PDA derived)     │
        │  │                                         │
        │  │  Position: ["position", user, market]   │
        │  │  Order:    ["order", user, market]      │
        │  │  FlpStake: ["stake", user, pool]        │
        │  └────────────────────────────────────────┘
        │
        └──► USDC custody is collateral for ALL short markets
```

### Additional Account Types

**TokenVault** — Manages FAF token staking and revenue distribution:
- `tokenMint`, `tokenVaultTokenAccount`, `tokenPermissions`
- `stakeLevel[6]` — 6 tiers of staking with different fee boost multipliers
- `tokensStaked: StakeStats` — same pending/active/deactivating lifecycle as FLP
- Revenue share distributed per FAF staked

**TokenStake** — Per-user FAF token staking account:
- `owner`, `level`, `activeStakeAmount`
- `withdrawRequest[5]` — up to 5 pending withdrawals
- Trade tracking for volume-based rewards

**ProtocolVault** — Protocol fee accumulator:
- `tokenAccount` — holds collected protocol fees
- `feeShareBps` — protocol's cut of total fees

**Referral** — Referral tracking per user:
- Links to referrer's `TokenStakeAccount` and `BoosterAccount`
- Referral rebates paid from custody fees
