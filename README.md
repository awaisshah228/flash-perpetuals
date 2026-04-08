# Flash Trade Perpetuals

Anchor program for Flash Trade Perpetuals Exchange, generated from on-chain IDL v15.2.0.

**Program ID:** `FLASH6Lo6h3iasJKWDs2F8TkW2UKf3s15C8PMGuVfgBn`

## Prerequisites

- **Rust** (1.79+): https://rustup.rs
- **Solana CLI** (v2.1+)
- **Anchor CLI** (v0.30.1)
- **Node.js** (v18+)

## Install Dependencies

### 1. Solana CLI

```bash
sh -c "$(curl -sSfL https://release.anza.xyz/v2.1.21/install)"
```

Add to your shell profile (`~/.zshrc` or `~/.bashrc`):

```bash
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
```

Reload your shell:

```bash
source ~/.zshrc
```

Verify:

```bash
solana --version
```

### 2. Solana Keypair

If you don't have one already:

```bash
solana-keygen new --no-bip39-passphrase
```

Set to localnet for testing:

```bash
solana config set --url localhost
```

### 3. Anchor CLI

```bash
cargo install --git https://github.com/coral-xyz/anchor avm --force
avm install 0.30.1
avm use 0.30.1
```

Verify:

```bash
anchor --version
# anchor-cli 0.30.1
```

### 4. Node Dependencies

```bash
cd perpetuals
npm install
```

## Build

```bash
anchor build
```

This compiles the Rust program and generates the IDL at `target/idl/perpetuals.json`.

## Test

### Run All Tests

```bash
anchor test
```

This starts a local Solana validator, deploys the program, and runs all test suites.

### Run Individual Test Suites

```bash
npm run test:admin      # Admin instructions (init, pools, custodies, markets, configs)
npm run test:trading    # Trading (open/close position, swap, collateral, liquidate)
npm run test:liquidity  # Liquidity (add/remove, compounding)
npm run test:staking    # Staking (deposit, unstake, withdraw, collect)
npm run test:orders     # Orders (limit orders, trigger orders)
npm run test:queries    # Queries (PnL, prices, quotes, AUM)
npm run test:migration  # Migration (FLP, market orders, positions, stakes)
```

### Run Tests Without Restarting Validator

If you already have a local validator running:

```bash
anchor test --skip-local-validator
```

### Run a Specific Test by Name

```bash
anchor test -- --grep "open_position"
```

## Test Coverage

| Suite | Instructions | Description |
|-------|-------------|-------------|
| admin.ts | 52 | Protocol init, pool/custody/market management, configs, fees, oracles |
| trading.ts | 16 | Open/close position, swap, collateral, liquidate, increase/decrease size |
| liquidity.ts | 6 | Add/remove liquidity, compounding, compound fees |
| staking.ts | 11 | Deposit, unstake (instant/request), withdraw, collect rewards |
| orders.ts | 11 | Limit orders, trigger orders (stop-loss/take-profit), execute, cancel |
| queries.ts | 24 | PnL, prices, quotes, AUM, liquidation state, compounding data |
| migration.ts | 4 | FLP migration, market order/position migration, stake migration |
| **Total** | **120** | **All program instructions covered** |

## Project Structure

```
perpetuals/
├── Anchor.toml                     # Anchor config (program ID, cluster, test script)
├── Cargo.toml                      # Rust workspace
├── package.json                    # Node dependencies and test scripts
├── idl/
│   └── perpetuals.json             # On-chain IDL v15.2.0 (source of truth)
├── programs/perpetuals/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs                  # Program entrypoint (120 instructions)
│       ├── error.rs                # 72 error codes
│       ├── math.rs                 # Checked arithmetic
│       ├── state/                  # Account types and business logic
│       │   ├── perpetuals_state.rs # Global state, token transfer helpers
│       │   ├── pool.rs             # Pool with pricing, fees, PnL, AUM
│       │   ├── custody.rs          # Custody with borrow rate model
│       │   ├── position.rs         # Position with leverage
│       │   ├── market.rs           # Market (target + collateral custody)
│       │   ├── oracle.rs           # Oracle price (Custom, Pyth)
│       │   ├── multisig.rs         # Multi-signature admin
│       │   ├── accounts.rs         # IDL account structs
│       │   ├── params.rs           # Instruction parameter structs
│       │   ├── events.rs           # Event/log structs
│       │   └── types.rs            # Shared types and enums
│       └── instructions/           # Instruction handlers
│           ├── admin.rs            # 52 admin instructions
│           ├── trading.rs          # 16 trading instructions
│           ├── liquidity.rs        # 6 liquidity instructions
│           ├── staking.rs          # 9 staking instructions
│           ├── orders.rs           # 9 order instructions
│           ├── queries.rs          # 24 query instructions
│           └── migration.rs        # 4 migration instructions
└── tests/                          # TypeScript integration tests
    ├── helpers.ts                  # PDA derivation + default configs
    ├── admin.ts
    ├── trading.ts
    ├── liquidity.ts
    ├── staking.ts
    ├── orders.ts
    ├── queries.ts
    └── migration.ts
```

## Admin Control & Multisig System

All administrative operations are gated behind an **on-chain multisig** (M-of-N threshold signature scheme). No single key can unilaterally modify the protocol.

### How It Works

- A **Multisig** PDA account (seeded `"multisig"`) stores up to **6 signers** and a configurable `min_signatures` threshold.
- Every admin instruction requires the `admin` signer to be one of the registered multisig signers.
- When an admin submits an instruction, it is hashed (instruction type + accounts + params) and their signature is recorded.
- If `min_signatures` is greater than 1, additional signers must submit the **same instruction** (same accounts, same params) until the threshold is met. Only then does the instruction execute.
- If a different instruction is submitted before the threshold is reached, all prior signatures are reset.

### Initialization

The `init` instruction bootstraps the protocol. It can only be called by the **program's upgrade authority** (verified against the on-chain `ProgramData` account). During init, the caller provides the initial set of multisig signers via `remaining_accounts` and sets the `min_signatures` threshold.

### Admin-Controlled Operations (52 instructions)

| Category | Instructions |
|----------|-------------|
| **Pool Management** | `add_pool`, `remove_pool`, `set_pool_config` |
| **Custody Management** | `add_custody`, `remove_custody`, `set_custody_config`, `add_custody_token22_account` |
| **Market Management** | `add_market`, `remove_market`, `set_market_config` |
| **Permissions** | `set_permissions` (global, pool, market, custody level) |
| **Fee Configuration** | `set_fee_share`, `set_protocol_fee_share`, `set_custody_token_multiplier` |
| **Oracle Control** | `set_custom_oracle_price`, `add_internal_oracle`, `set_internal_current_price`, `set_internal_ema_price`, `set_internal_lazer_price` |
| **Fee Withdrawal** | `withdraw_fees`, `withdraw_sol_fees`, `withdraw_instant_fees`, `withdraw_unclaimed_tokens`, `withdraw_token` |
| **Staking & LP Setup** | `init_staking`, `init_compounding`, `init_token_vault`, `init_rebate_vault`, `init_revenue_token_account` |
| **Rewards** | `set_token_reward`, `distribute_token_reward`, `set_token_stake_level` |
| **Protocol Config** | `set_perpetuals_config`, `set_whitelist_config`, `set_lp_token_price`, `set_position_price_impact` |
| **Signer Management** | `set_admin_signers` (change signers/threshold — itself requires multisig approval) |
| **Revenue** | `collect_revenue`, `move_protocol_fees`, `swap_fee_internal`, `settle_rebates` |
| **Migration** | `rename_flp`, `reimburse`, `resize_internal_oracle`, `resize_token_stake` |
| **Referrals** | `create_whitelist`, `create_referral` |

### Key Security Properties

- **No single point of failure**: `min_signatures > 1` ensures no single compromised key can alter the protocol.
- **Upgrade authority gates init**: Only the program deployer can bootstrap the multisig — after that, the multisig governs itself.
- **Self-governing**: Changing the signer set (`set_admin_signers`) itself requires multisig approval, preventing unauthorized takeover.
- **Instruction-level hashing**: Signatures are tied to the exact instruction parameters. Changing any parameter invalidates all collected signatures.

## Troubleshooting

**`anchor: command not found`**
Make sure `avm` installed anchor and it's in your PATH:
```bash
export PATH="$HOME/.avm/bin:$PATH"
```

**`solana: command not found`**
Add Solana to PATH:
```bash
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
```

**`error: package requires edition2024`**
Update your Rust toolchain:
```bash
rustup update
```

**Tests hang or timeout**
Increase the timeout or check if solana-test-validator is already running:
```bash
pkill solana-test-validator
anchor test
```
