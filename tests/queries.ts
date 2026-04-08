import * as anchor from "@coral-xyz/anchor";
import type { Program } from "@coral-xyz/anchor";
const { BN } = anchor;
import {
  Keypair,
  PublicKey,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  createMint,
  createAccount,
  mintTo,
  ASSOCIATED_TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { assert } from "chai";

import {
  findPerpetualsPda,
  findMultisigPda,
  findTransferAuthorityPda,
  findPoolPda,
  findCustodyPda,
  findCustodyTokenAccountPda,
  findMarketPda,
  findPositionPda,
  findEventAuthorityPda,
  findCustomOraclePda,
  findMetadataPda,
  findLpTokenMintPda,
  findCompoundingTokenMintPda,
  findCompoundingVaultPda,
  findFlpStakePda,
  findStakedLpVaultPda,
  defaultPermissions,
  defaultMarketPermissions,
  defaultOracleParams,
  defaultPricingParams,
  defaultFees,
  defaultBorrowRate,
  defaultTokenRatios,
  defaultOraclePrice,
  defaultVoltageMultiplier,
  PERPETUALS_PROGRAM_ID,
  METADATA_PROGRAM_ID,
} from "./helpers";

const SYSVAR_INSTRUCTIONS_PUBKEY = new PublicKey(
  "Sysvar1nstructions1111111111111111111111111"
);

describe("Perpetuals Query Instructions", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.Perpetuals as Program;

  const admin = (provider.wallet as any).payer;
  const programId = program.programId;

  // PDAs
  const [perpetuals] = findPerpetualsPda(programId);
  const [multisig] = findMultisigPda(programId);
  const [transferAuthority] = findTransferAuthorityPda(programId);
  const [eventAuthority] = findEventAuthorityPda(programId);

  // Pool
  const poolName = "test-pool";
  const [pool] = findPoolPda(poolName, programId);
  const [lpTokenMint] = findLpTokenMintPda(pool, programId);
  const [lpMetadataAccount] = findMetadataPda(lpTokenMint);

  // Compounding
  const [compoundingTokenMint] = findCompoundingTokenMintPda(pool, programId);
  const [compoundingVault] = findCompoundingVaultPda(pool, programId);
  const [compoundingMetadata] = findMetadataPda(compoundingTokenMint);

  // Staking
  const [stakedLpVault] = findStakedLpVaultPda(pool, programId);

  // Token mints (created in before hook)
  let custodyMint: PublicKey;
  let collateralMint: PublicKey;

  // Custody PDAs (derived after mints are created)
  let custody: PublicKey;
  let custodyTokenAccount: PublicKey;
  let oracleAccount: PublicKey;
  let collateralCustody: PublicKey;
  let collateralCustodyTokenAccount: PublicKey;
  let collateralOracleAccount: PublicKey;
  let market: PublicKey;
  let position: PublicKey;

  // User keypair and token accounts
  const user = Keypair.generate();
  let userCustodyTokenAccount: PublicKey;
  let userCollateralTokenAccount: PublicKey;
  let userLpTokenAccount: PublicKey;
  let userCompoundingTokenAccount: PublicKey;

  before(async () => {
    // Airdrop SOL to user
    const sig = await provider.connection.requestAirdrop(
      user.publicKey,
      10 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(sig);

    // Create test token mints
    custodyMint = await createMint(
      provider.connection,
      admin,
      admin.publicKey,
      null,
      6
    );
    collateralMint = await createMint(
      provider.connection,
      admin,
      admin.publicKey,
      null,
      6
    );

    // Derive custody PDAs
    [custody] = findCustodyPda(pool, custodyMint, programId);
    [custodyTokenAccount] = findCustodyTokenAccountPda(
      pool,
      custodyMint,
      programId
    );
    [oracleAccount] = findCustomOraclePda(custodyMint, programId);

    [collateralCustody] = findCustodyPda(pool, collateralMint, programId);
    [collateralCustodyTokenAccount] = findCustodyTokenAccountPda(
      pool,
      collateralMint,
      programId
    );
    [collateralOracleAccount] = findCustomOraclePda(
      collateralMint,
      programId
    );

    [market] = findMarketPda(
      pool,
      custody,
      collateralCustody,
      "long",
      programId
    );

    [position] = findPositionPda(user.publicKey, pool, market, programId);

    // Create user token accounts
    userCustodyTokenAccount = await createAccount(
      provider.connection,
      admin,
      custodyMint,
      user.publicKey
    );
    userCollateralTokenAccount = await createAccount(
      provider.connection,
      admin,
      collateralMint,
      user.publicKey
    );

    // Mint tokens to user accounts
    await mintTo(
      provider.connection,
      admin,
      custodyMint,
      userCustodyTokenAccount,
      admin.publicKey,
      1_000_000_000_000 // 1,000,000 tokens (6 decimals)
    );
    await mintTo(
      provider.connection,
      admin,
      collateralMint,
      userCollateralTokenAccount,
      admin.publicKey,
      1_000_000_000_000 // 1,000,000 tokens (6 decimals)
    );
  });

  // ============================================================
  // 1. Protocol Setup
  // ============================================================
  describe("Protocol Setup", () => {
    it("should initialize the protocol (test_init)", async () => {
      const tx = await program.methods
        .testInit({
          minSignatures: 1,
          permissions: defaultPermissions(),
        })
        .accounts({
          upgradeAuthority: admin.publicKey,
          multisig,
          transferAuthority,
          perpetuals,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .remainingAccounts([
          {
            pubkey: admin.publicKey,
            isSigner: false,
            isWritable: false,
          },
        ])
        .rpc();

      assert.ok(tx, "test_init transaction should succeed");
    });

    it("should set admin signers", async () => {
      const tx = await program.methods
        .setAdminSigners({
          minSignatures: 1,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
        })
        .remainingAccounts([
          {
            pubkey: admin.publicKey,
            isSigner: false,
            isWritable: false,
          },
        ])
        .rpc();

      assert.ok(tx, "set_admin_signers transaction should succeed");
    });

    it("should add a pool", async () => {
      const tx = await program.methods
        .addPool({
          name: poolName,
          permissions: defaultPermissions(),
          maxAumUsd: new BN(1_000_000_000_000),
          metadataTitle: "Test FLP",
          metadataSymbol: "tFLP",
          metadataUri: "https://test.flash.trade/flp",
          stakingFeeShareBps: new BN(5000),
          vpVolumeFactor: 1,
          stakingFeeBoostBps: [
            new BN(0),
            new BN(0),
            new BN(0),
            new BN(0),
            new BN(0),
            new BN(0),
          ],
          minLpPriceUsd: new BN(0),
          maxLpPriceUsd: new BN(1_000_000_000_000),
          thresholdUsd: new BN(0),
        })
        .accounts({
          admin: admin.publicKey,
          oracleAuthority: admin.publicKey,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          lpTokenMint,
          metadataAccount: lpMetadataAccount,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          metadataProgram: METADATA_PROGRAM_ID,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();

      assert.ok(tx, "add_pool transaction should succeed");
    });

    it("should add internal oracle for target custody mint", async () => {
      const tx = await program.methods
        .addInternalOracle({
          expo: -6,
          lazerFeedId: 0,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          custodyTokenMint: custodyMint,
          intOracleAccount: oracleAccount,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();

      assert.ok(tx, "add_internal_oracle for target mint should succeed");
    });

    it("should add internal oracle for collateral custody mint", async () => {
      const tx = await program.methods
        .addInternalOracle({
          expo: -6,
          lazerFeedId: 0,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          custodyTokenMint: collateralMint,
          intOracleAccount: collateralOracleAccount,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();

      assert.ok(
        tx,
        "add_internal_oracle for collateral mint should succeed"
      );
    });

    it("should add target custody", async () => {
      const tx = await program.methods
        .addCustody({
          isStable: false,
          depegAdjustment: false,
          isVirtual: false,
          inversePrice: false,
          token22: false,
          oracle: defaultOracleParams(oracleAccount),
          pricing: defaultPricingParams(),
          permissions: defaultPermissions(),
          fees: defaultFees(),
          borrowRate: defaultBorrowRate(),
          ratios: [{ target: new BN(10000), min: new BN(0), max: new BN(10000) }],
          tokenAmountMultiplier: new BN(1),
          minReserveUsd: new BN(0),
          limitPriceBufferBps: new BN(100),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          custody,
          custodyTokenAccount,
          custodyTokenMint: custodyMint,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();

      assert.ok(tx, "add target custody should succeed");
    });

    it("should add collateral custody", async () => {
      const tx = await program.methods
        .addCustody({
          isStable: true,
          depegAdjustment: false,
          isVirtual: false,
          inversePrice: false,
          token22: false,
          oracle: defaultOracleParams(collateralOracleAccount),
          pricing: defaultPricingParams(),
          permissions: defaultPermissions(),
          fees: defaultFees(),
          borrowRate: defaultBorrowRate(),
          ratios: [defaultTokenRatios(), defaultTokenRatios()],
          tokenAmountMultiplier: new BN(1),
          minReserveUsd: new BN(0),
          limitPriceBufferBps: new BN(100),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          custody: collateralCustody,
          custodyTokenAccount: collateralCustodyTokenAccount,
          custodyTokenMint: collateralMint,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();

      assert.ok(tx, "add collateral custody should succeed");
    });

    it("should set custom oracle price for target custody", async () => {
      const tx = await program.methods
        .setCustomOraclePrice({
          price: new BN(100_000_000),
          expo: -6,
          conf: new BN(100_000),
          ema: new BN(100_000_000),
          publishTime: new BN(Math.floor(Date.now() / 1000)),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          perpetuals,
          pool,
          custody,
          oracleAccount,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      assert.ok(
        tx,
        "set_custom_oracle_price for target custody should succeed"
      );
    });

    it("should set custom oracle price for collateral custody", async () => {
      const tx = await program.methods
        .setCustomOraclePrice({
          price: new BN(1_000_000),
          expo: -6,
          conf: new BN(1_000),
          ema: new BN(1_000_000),
          publishTime: new BN(Math.floor(Date.now() / 1000)),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          perpetuals,
          pool,
          custody: collateralCustody,
          oracleAccount: collateralOracleAccount,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      assert.ok(
        tx,
        "set_custom_oracle_price for collateral custody should succeed"
      );
    });

    it("should add a long market", async () => {
      const tx = await program.methods
        .addMarket({
          side: { long: {} },
          correlation: true,
          maxPayoffBps: new BN(10_000),
          permissions: defaultMarketPermissions(),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          market,
          targetCustody: custody,
          collateralCustody,
          systemProgram: SystemProgram.programId,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();

      assert.ok(tx, "add_market transaction should succeed");
    });
  });

  // ============================================================
  // 2. Add Liquidity (prerequisite for LP and position queries)
  // ============================================================
  describe("Add Liquidity", () => {
    it("should create LP token account for user", async () => {
      userLpTokenAccount = await createAccount(
        provider.connection,
        admin,
        lpTokenMint,
        user.publicKey
      );

      assert.ok(userLpTokenAccount, "User LP token account should be created");
    });

    it("should add liquidity to the pool", async () => {
      const tx = await program.methods
        .addLiquidity({
          amountIn: new BN(100_000_000), // 100 tokens
          minLpAmountOut: new BN(1),
        })
        .accounts({
          owner: user.publicKey,
          fundingAccount: userCustodyTokenAccount,
          lpTokenAccount: userLpTokenAccount,
          transferAuthority,
          perpetuals,
          pool,
          custody,
          custodyOracleAccount: oracleAccount,
          custodyTokenAccount,
          lpTokenMint,
          tokenProgram: TOKEN_PROGRAM_ID,
          eventAuthority,
          program: programId,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
          fundingMint: custodyMint,
          fundingTokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([user])
        .rpc();

      assert.ok(tx, "add_liquidity transaction should succeed");
    });
  });

  // ============================================================
  // 3. Open Position (prerequisite for position-related queries)
  // ============================================================
  describe("Open Position", () => {
    it("should open a long position", async () => {
      const tx = await program.methods
        .openPosition({
          priceWithSlippage: {
            price: new BN(150_000_000),
            exponent: -6,
          },
          collateralAmount: new BN(100_000_000), // 100 tokens
          sizeAmount: new BN(5_000_000), // 5 tokens (~5x leverage)
          privilege: { none: {} },
        })
        .accounts({
          owner: user.publicKey,
          feePayer: user.publicKey,
          fundingAccount: userCollateralTokenAccount,
          transferAuthority,
          perpetuals,
          pool,
          position,
          market,
          targetCustody: custody,
          targetOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          collateralCustodyTokenAccount,
          systemProgram: SystemProgram.programId,
          fundingTokenProgram: TOKEN_PROGRAM_ID,
          eventAuthority,
          program: programId,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
          fundingMint: collateralMint,
        })
        .signers([user])
        .rpc();

      assert.ok(tx, "open_position transaction should succeed");

      const positionAccount = await (program.account as any).position.fetch(position);
      assert.ok(positionAccount, "Position account should exist");
    });
  });

  // ============================================================
  // 4. Init Compounding (prerequisite for compounding queries)
  // ============================================================
  describe("Init Compounding", () => {
    it("should initialize staking for custody", async () => {
      const tx = await program.methods
        .initStaking({
          stakingFeeShareBps: new BN(5000),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          custody,
          lpTokenMint,
          stakedLpTokenAccount: stakedLpVault,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();

      assert.ok(tx, "init_staking transaction should succeed");
    });

    it("should initialize compounding for the pool", async () => {
      const tx = await program.methods
        .initCompounding({
          feeShareBps: new BN(1000),
          metadataTitle: "Compounding Test FLP",
          metadataSymbol: "cFLP",
          metadataUri: "https://test.flash.trade/cflp",
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          lpTokenMint,
          compoundingVault,
          compoundingTokenMint,
          metadataAccount: compoundingMetadata,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          metadataProgram: METADATA_PROGRAM_ID,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();

      assert.ok(tx, "init_compounding transaction should succeed");
    });

    it("should create compounding token account for user", async () => {
      userCompoundingTokenAccount = await createAccount(
        provider.connection,
        admin,
        compoundingTokenMint,
        user.publicKey
      );

      assert.ok(
        userCompoundingTokenAccount,
        "User compounding token account should be created"
      );
    });
  });

  // ============================================================
  // 5. Query Instructions - Basic Pool/Custody Queries
  // ============================================================
  describe("Basic Pool/Custody Queries", () => {
    it("get_oracle_price - should return oracle price data", async () => {
      const result = await program.methods
        .getOraclePrice({})
        .accounts({
          perpetuals,
          pool,
          custody,
          custodyOracleAccount: oracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_oracle_price should return data");
      console.log("Oracle price result:", JSON.stringify(result));
    });

    it("get_assets_under_management - should return AUM data", async () => {
      const result = await program.methods
        .getAssetsUnderManagement({})
        .accounts({
          perpetuals,
          pool,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_assets_under_management should return data");
      console.log("AUM result:", JSON.stringify(result));
    });

    it("get_lp_token_price - should return LP token price", async () => {
      const result = await program.methods
        .getLpTokenPrice({})
        .accounts({
          perpetuals,
          pool,
          lpTokenMint,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_lp_token_price should return data");
      console.log("LP token price result:", JSON.stringify(result));
    });
  });

  // ============================================================
  // 6. Query Instructions - Entry/Exit Price Queries
  // ============================================================
  describe("Entry/Exit Price Queries", () => {
    it("get_entry_price_and_fee - should return entry price and fee", async () => {
      const result = await program.methods
        .getEntryPriceAndFee({
          collateral: new BN(100_000_000),
          size: new BN(500_000_000),
          side: { long: {} },
        })
        .accounts({
          perpetuals,
          pool,
          market,
          targetCustody: custody,
          targetOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_entry_price_and_fee should return data");
      console.log("Entry price and fee result:", JSON.stringify(result));
    });

    it("get_exit_price_and_fee - should return exit price and fee", async () => {
      const result = await program.methods
        .getExitPriceAndFee({})
        .accounts({
          perpetuals,
          pool,
          position,
          market,
          targetCustody: custody,
          targetOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_exit_price_and_fee should return data");
      console.log("Exit price and fee result:", JSON.stringify(result));
    });
  });

  // ============================================================
  // 7. Query Instructions - Position Queries
  // ============================================================
  describe("Position Queries", () => {
    it("get_pnl - should return PnL data", async () => {
      const result = await program.methods
        .getPnl({})
        .accounts({
          perpetuals,
          pool,
          position,
          market,
          targetCustody: custody,
          custodyOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_pnl should return data");
      console.log("PnL result:", JSON.stringify(result));
    });

    it("get_liquidation_price - should return liquidation price", async () => {
      const result = await program.methods
        .getLiquidationPrice({})
        .accounts({
          perpetuals,
          pool,
          position,
          market,
          targetCustody: custody,
          targetOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_liquidation_price should return data");
      console.log("Liquidation price result:", JSON.stringify(result));
    });

    it("get_liquidation_state - should return liquidation state", async () => {
      const result = await program.methods
        .getLiquidationState({})
        .accounts({
          perpetuals,
          pool,
          position,
          market,
          targetCustody: custody,
          targetOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_liquidation_state should return data");
      console.log("Liquidation state result:", JSON.stringify(result));
    });

    it("get_position_data - should return position data", async () => {
      const result = await program.methods
        .getPositionData({})
        .accounts({
          perpetuals,
          pool,
          position,
          market,
          targetCustody: custody,
          custodyOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_position_data should return data");
      console.log("Position data result:", JSON.stringify(result));
    });
  });

  // ============================================================
  // 8. Query Instructions - Open/Close Position Quotes
  // ============================================================
  describe("Position Quote Queries", () => {
    it("get_open_position_quote - should return open position quote", async () => {
      const result = await program.methods
        .getOpenPositionQuote({
          amountIn: new BN(100_000_000),
          leverage: new BN(50_000), // 5x
          privilege: { none: {} },
          discountIndex: null,
          limitPrice: null,
          takeProfitPrice: null,
          stopLossPrice: null,
        })
        .accounts({
          perpetuals,
          pool,
          market,
          targetCustody: custody,
          targetOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          receivingCustody: collateralCustody,
          receivingCustodyOracleAccount: collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_open_position_quote should return data");
      console.log("Open position quote result:", JSON.stringify(result));
    });

    it("get_close_position_quote - should return close position quote", async () => {
      const result = await program.methods
        .getClosePositionQuote({
          sizeDeltaUsd: new BN(0),
          privilege: { none: {} },
          discountIndex: null,
          triggerPrice: null,
        })
        .accounts({
          perpetuals,
          pool,
          market,
          position,
          targetCustody: custody,
          targetOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          dispensingCustody: collateralCustody,
          dispensingOracleAccount: collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_close_position_quote should return data");
      console.log("Close position quote result:", JSON.stringify(result));
    });
  });

  // ============================================================
  // 9. Query Instructions - Collateral Quotes
  // ============================================================
  describe("Collateral Quote Queries", () => {
    it("get_add_collateral_quote - should return add collateral quote", async () => {
      const result = await program.methods
        .getAddCollateralQuote({
          amountIn: new BN(50_000_000),
        })
        .accounts({
          perpetuals,
          pool,
          position,
          market,
          targetCustody: custody,
          targetOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          receivingCustody: collateralCustody,
          receivingOracleAccount: collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_add_collateral_quote should return data");
      console.log("Add collateral quote result:", JSON.stringify(result));
    });

    it("get_remove_collateral_quote - should return remove collateral quote", async () => {
      const result = await program.methods
        .getRemoveCollateralQuote({
          collateralDeltaUsd: new BN(10_000_000),
        })
        .accounts({
          perpetuals,
          pool,
          position,
          market,
          targetCustody: custody,
          targetOracleAccount: oracleAccount,
          collateralCustody,
          collateralOracleAccount,
          dispensingCustody: collateralCustody,
          dispensingOracleAccount: collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_remove_collateral_quote should return data");
      console.log("Remove collateral quote result:", JSON.stringify(result));
    });
  });

  // ============================================================
  // 10. Query Instructions - Swap Query
  // ============================================================
  describe("Swap Query", () => {
    it("get_swap_amount_and_fees - should return swap amount and fees", async () => {
      const result = await program.methods
        .getSwapAmountAndFees({
          amountIn: new BN(10_000_000),
        })
        .accounts({
          perpetuals,
          pool,
          receivingCustody: custody,
          receivingCustodyOracleAccount: oracleAccount,
          dispensingCustody: collateralCustody,
          dispensingCustodyOracleAccount: collateralOracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_swap_amount_and_fees should return data");
      console.log("Swap amount and fees result:", JSON.stringify(result));
    });
  });

  // ============================================================
  // 11. Query Instructions - Liquidity Amount Queries
  // ============================================================
  describe("Liquidity Amount Queries", () => {
    it("get_add_liquidity_amount_and_fee - should return add liquidity amount and fee", async () => {
      const result = await program.methods
        .getAddLiquidityAmountAndFee({
          amountIn: new BN(50_000_000),
        })
        .accounts({
          perpetuals,
          pool,
          custody,
          custodyOracleAccount: oracleAccount,
          lpTokenMint,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(
        result,
        "get_add_liquidity_amount_and_fee should return data"
      );
      console.log(
        "Add liquidity amount and fee result:",
        JSON.stringify(result)
      );
    });

    it("get_remove_liquidity_amount_and_fee - should return remove liquidity amount and fee", async () => {
      const result = await program.methods
        .getRemoveLiquidityAmountAndFee({
          lpAmountIn: new BN(10_000_000),
        })
        .accounts({
          perpetuals,
          pool,
          custody,
          custodyOracleAccount: oracleAccount,
          lpTokenMint,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(
        result,
        "get_remove_liquidity_amount_and_fee should return data"
      );
      console.log(
        "Remove liquidity amount and fee result:",
        JSON.stringify(result)
      );
    });
  });

  // ============================================================
  // 12. Query Instructions - Compounding Queries
  // ============================================================
  describe("Compounding Queries", () => {
    it("should verify compounding instructions exist in IDL", async () => {
      assert.ok(
        program.methods["getCompoundingTokenPrice"],
        "get_compounding_token_price instruction should exist in IDL"
      );
      assert.ok(
        program.methods["getCompoundingTokenData"],
        "get_compounding_token_data instruction should exist in IDL"
      );
      assert.ok(
        program.methods["getAddCompoundingLiquidityAmountAndFee"],
        "get_add_compounding_liquidity_amount_and_fee instruction should exist in IDL"
      );
      assert.ok(
        program.methods["getRemoveCompoundingLiquidityAmountAndFee"],
        "get_remove_compounding_liquidity_amount_and_fee instruction should exist in IDL"
      );
    });

    it("get_compounding_token_price - should return compounding token price", async () => {
      const result = await program.methods
        .getCompoundingTokenPrice({})
        .accounts({
          perpetuals,
          pool,
          lpTokenMint,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_compounding_token_price should return data");
      console.log("Compounding token price result:", JSON.stringify(result));
    });

    it("get_compounding_token_data - should return compounding token data", async () => {
      const result = await program.methods
        .getCompoundingTokenData({})
        .accounts({
          perpetuals,
          pool,
          lpTokenMint,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(result, "get_compounding_token_data should return data");
      console.log("Compounding token data result:", JSON.stringify(result));
    });

    it("get_add_compounding_liquidity_amount_and_fee - should return amount and fee", async () => {
      const result = await program.methods
        .getAddCompoundingLiquidityAmountAndFee({
          amountIn: new BN(50_000_000),
        })
        .accounts({
          perpetuals,
          pool,
          inCustody: custody,
          inCustodyOracleAccount: oracleAccount,
          rewardCustody: custody,
          rewardCustodyOracleAccount: oracleAccount,
          lpTokenMint,
          compoundingTokenMint,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(
        result,
        "get_add_compounding_liquidity_amount_and_fee should return data"
      );
      console.log(
        "Add compounding liquidity amount and fee result:",
        JSON.stringify(result)
      );
    });

    it("get_remove_compounding_liquidity_amount_and_fee - should return amount and fee", async () => {
      const result = await program.methods
        .getRemoveCompoundingLiquidityAmountAndFee({
          compoundingAmountIn: new BN(1_000_000),
        })
        .accounts({
          perpetuals,
          pool,
          outCustody: custody,
          outCustodyOracleAccount: oracleAccount,
          rewardCustody: custody,
          rewardCustodyOracleAccount: oracleAccount,
          lpTokenMint,
          compoundingTokenMint,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
        })
        .view();

      assert.ok(
        result,
        "get_remove_compounding_liquidity_amount_and_fee should return data"
      );
      console.log(
        "Remove compounding liquidity amount and fee result:",
        JSON.stringify(result)
      );
    });
  });
});
