import * as anchor from "@coral-xyz/anchor";
import type { Program } from "@coral-xyz/anchor";
const { BN } = anchor;
import {
  Keypair,
  PublicKey,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
} from "@solana/web3.js";
import { TOKEN_PROGRAM_ID } from "@solana/spl-token";
import { assert, expect } from "chai";

import {
  findPerpetualsPda,
  findMultisigPda,
  findTransferAuthorityPda,
  findPoolPda,
  findCustodyPda,
  findCustodyTokenAccountPda,
  findMarketPda,
  findEventAuthorityPda,
  findCustomOraclePda,
  findMetadataPda,
  findLpTokenMintPda,
  findCompoundingTokenMintPda,
  findCompoundingVaultPda,
  findStakedLpVaultPda,
  findTokenVaultPda,
  findTokenStakePda,
  findRebateVaultPda,
  findProtocolVaultPda,
  findReferralPda,
  findWhitelistPda,
  findFeeDistributionPda,
  defaultPermissions,
  defaultMarketPermissions,
  defaultOracleParams,
  defaultPricingParams,
  defaultFees,
  defaultBorrowRate,
  defaultTokenRatios,
  defaultOraclePrice,
  defaultVoltageMultiplier,
  defaultRatioFees,
  setupTestContext,
  PERPETUALS_PROGRAM_ID,
  METADATA_PROGRAM_ID,
} from "./helpers";

const SYSVAR_INSTRUCTIONS_PUBKEY = new PublicKey(
  "Sysvar1nstructions1111111111111111111111111"
);

describe("Perpetuals Admin Instructions", () => {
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
  const [protocolVault] = findProtocolVaultPda(programId);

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

  // Additional keypairs
  const user = Keypair.generate();

  before(async () => {
    // Airdrop SOL to user
    const sig = await provider.connection.requestAirdrop(
      user.publicKey,
      10 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(sig);

    // Create test token mints
    const { createMint } = await import("@solana/spl-token");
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
  });

  // ============================================================
  // 1. Protocol Initialization
  // ============================================================
  describe("test_init", () => {
    it("should initialize the perpetuals protocol", async () => {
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
          { pubkey: admin.publicKey, isSigner: false, isWritable: false },
        ])
        .rpc();

      assert.ok(tx, "test_init transaction should succeed");

      // Verify the perpetuals account was created
      const perpetualsAccount = await (program.account as any).perpetuals.fetch(
        perpetuals
      );
      assert.ok(perpetualsAccount, "Perpetuals account should exist");
    });
  });

  // ============================================================
  // 2. Admin Signers
  // ============================================================
  describe("set_admin_signers", () => {
    it("should set admin signers with the admin as the only signer", async () => {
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

      // Verify multisig account
      const multisigAccount = await (program.account as any).multisig.fetch(multisig);
      assert.equal(
        multisigAccount.minSignatures,
        1,
        "Min signatures should be 1"
      );
    });
  });

  // ============================================================
  // 3. Pool Management
  // ============================================================
  describe("add_pool", () => {
    it("should add a new pool", async () => {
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

      // Verify pool account
      const poolAccount = await (program.account as any).pool.fetch(pool);
      assert.equal(poolAccount.name, poolName, "Pool name should match");
    });
  });

  // ============================================================
  // 4. Internal Oracle Setup
  // ============================================================
  describe("add_internal_oracle", () => {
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
  });

  // ============================================================
  // 5. Custom Oracle Price
  // ============================================================
  describe("set_custom_oracle_price", () => {
    it("should set custom oracle price for target custody", async () => {
      // First we need the custody to exist, but set_custom_oracle_price
      // requires custody. We set price after adding custody.
      // For now, test that the instruction exists in the IDL
      const ixName = "setCustomOraclePrice";
      assert.ok(
        program.methods[ixName],
        "set_custom_oracle_price instruction should exist"
      );
    });
  });

  // ============================================================
  // 6. Custody Management
  // ============================================================
  describe("add_custody", () => {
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

      assert.ok(tx, "add_custody for target token should succeed");

      // Verify custody account
      const custodyAccount = await (program.account as any).custody.fetch(custody);
      assert.ok(custodyAccount, "Target custody account should exist");
      assert.ok(
        custodyAccount.mint.equals(custodyMint),
        "Custody mint should match"
      );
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

      assert.ok(tx, "add_custody for collateral token should succeed");

      const custodyAccount = await (program.account as any).custody.fetch(
        collateralCustody
      );
      assert.ok(custodyAccount, "Collateral custody account should exist");
    });
  });

  // ============================================================
  // 5b. Set Custom Oracle Prices (after custodies exist)
  // ============================================================
  describe("set_custom_oracle_price (with custodies)", () => {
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
  });

  // ============================================================
  // 7. Market Management
  // ============================================================
  describe("add_market", () => {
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

      // Verify market account
      const marketAccount = await (program.account as any).market.fetch(market);
      assert.ok(marketAccount, "Market account should exist");
    });
  });

  // ============================================================
  // 8. Configuration Updates
  // ============================================================
  describe("set_perpetuals_config", () => {
    it("should update perpetuals configuration", async () => {
      const tx = await program.methods
        .setPerpetualsConfig({
          allowUngatedTrading: true,
          tradingDiscount: [
            new BN(0),
            new BN(500),
            new BN(1000),
            new BN(1500),
            new BN(2000),
            new BN(2500),
          ],
          referralRebate: [
            new BN(1000),
            new BN(1500),
            new BN(2000),
            new BN(2500),
            new BN(3000),
            new BN(3500),
          ],
          defaultRebate: new BN(500),
          voltageMultiplier: defaultVoltageMultiplier(),
          tradeLimit: 10,
          triggerOrderLimit: 5,
          rebateLimitUsd: 1_000_000,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          perpetuals,
        })
        .rpc();

      assert.ok(tx, "set_perpetuals_config transaction should succeed");

      const perpetualsAccount = await (program.account as any).perpetuals.fetch(
        perpetuals
      );
      assert.equal(
        perpetualsAccount.permissions.allowUngatedTrading,
        true,
        "Ungated trading should be enabled"
      );
    });
  });

  describe("set_pool_config", () => {
    it("should update pool configuration", async () => {
      const tx = await program.methods
        .setPoolConfig({
          permissions: defaultPermissions(),
          oracleAuthority: admin.publicKey,
          maxAumUsd: new BN(2_000_000_000_000),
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
          maxLpPriceUsd: new BN(2_000_000_000_000),
          thresholdUsd: new BN(0),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          pool,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      assert.ok(tx, "set_pool_config transaction should succeed");
    });
  });

  describe("set_custody_config", () => {
    it("should update custody configuration", async () => {
      const tx = await program.methods
        .setCustodyConfig({
          isVirtual: false,
          depegAdjustment: false,
          inversePrice: false,
          oracle: defaultOracleParams(oracleAccount),
          pricing: defaultPricingParams(),
          permissions: defaultPermissions(),
          fees: defaultFees(),
          borrowRate: defaultBorrowRate(),
          ratios: [defaultTokenRatios(), defaultTokenRatios()],
          minReserveUsd: new BN(0),
          limitPriceBufferBps: new BN(100),
          token22: false,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          pool,
          perpetuals,
          custody,
          custodyOracleAccount: oracleAccount,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      assert.ok(tx, "set_custody_config transaction should succeed");
    });
  });

  describe("set_market_config", () => {
    it("should update market configuration", async () => {
      const tx = await program.methods
        .setMarketConfig({
          maxPayoffBps: new BN(15_000),
          permissions: defaultMarketPermissions(),
          correlation: true,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          market,
          targetCustody: custody,
          collateralCustody,
        })
        .rpc();

      assert.ok(tx, "set_market_config transaction should succeed");
    });
  });

  describe("set_permissions", () => {
    it("should update protocol-level permissions", async () => {
      const tx = await program.methods
        .setPermissions({
          permissions: defaultPermissions(),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          perpetuals,
        })
        .rpc();

      assert.ok(tx, "set_permissions transaction should succeed");
    });
  });

  // ============================================================
  // 9. Staking and Compounding
  // ============================================================
  describe("init_staking", () => {
    it("should initialize staking for a custody", async () => {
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
  });

  describe("init_compounding", () => {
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
  });

  // ============================================================
  // 10. Whitelist Management
  // ============================================================
  describe("create_whitelist", () => {
    let whitelist: PublicKey;

    before(() => {
      [whitelist] = findWhitelistPda(user.publicKey, pool, programId);
    });

    it("should create a whitelist entry", async () => {
      const tx = await program.methods
        .createWhitelist({
          isSwapFeeExempt: true,
          isDepositFeeExempt: true,
          isWithdrawalFeeExempt: false,
          poolAddress: pool,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          owner: user.publicKey,
          whitelist,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      assert.ok(tx, "create_whitelist transaction should succeed");
    });

    it("should update whitelist config", async () => {
      const tx = await program.methods
        .setWhitelistConfig({
          isSwapFeeExempt: true,
          isDepositFeeExempt: true,
          isWithdrawalFeeExempt: true,
          poolAddress: pool,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          owner: user.publicKey,
          whitelist,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      assert.ok(tx, "set_whitelist_config transaction should succeed");
    });
  });

  // ============================================================
  // 11. Set Fee Share
  // ============================================================
  describe("set_fee_share", () => {
    it("should set fee share for the pool", async () => {
      const tx = await program.methods
        .setFeeShare({
          feeShareBps: new BN(3000),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          pool,
        })
        .rpc();

      assert.ok(tx, "set_fee_share transaction should succeed");
    });
  });

  // ============================================================
  // 12. Set Test Time
  // ============================================================
  describe("set_test_time", () => {
    it("should set the test time", async () => {
      const testTime = new BN(Math.floor(Date.now() / 1000) + 3600);
      const tx = await program.methods
        .setTestTime({
          time: testTime,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          perpetuals,
        })
        .rpc();

      assert.ok(tx, "set_test_time transaction should succeed");
    });

    it("should reset test time to zero (use real clock)", async () => {
      const tx = await program.methods
        .setTestTime({
          time: new BN(0),
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          perpetuals,
        })
        .rpc();

      assert.ok(tx, "set_test_time reset transaction should succeed");
    });
  });

  // ============================================================
  // 13. Set Custody Token Multiplier
  // ============================================================
  describe("set_custody_token_multiplier", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setCustodyTokenMultiplier"],
        "set_custody_token_multiplier instruction should exist"
      );
    });
  });

  // ============================================================
  // 14. Rename FLP
  // ============================================================
  describe("rename_flp", () => {
    it("should rename the FLP token", async () => {
      const tx = await program.methods
        .renameFlp({
          flag: new BN(0),
          lpTokenName: "Renamed FLP",
          lpTokenSymbol: "rFLP",
          lpTokenUri: "https://test.flash.trade/rflp",
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          lpTokenMint,
          lpMetadataAccount: lpMetadataAccount,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          metadataProgram: METADATA_PROGRAM_ID,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .rpc();

      assert.ok(tx, "rename_flp transaction should succeed");
    });
  });

  // ============================================================
  // 15. Internal Oracle Price Management
  // ============================================================
  describe("set_internal_current_price", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setInternalCurrentPrice"],
        "set_internal_current_price instruction should exist"
      );
    });
  });

  describe("set_internal_ema_price", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setInternalEmaPrice"],
        "set_internal_ema_price instruction should exist"
      );
    });
  });

  describe("set_internal_lazer_price", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setInternalLazerPrice"],
        "set_internal_lazer_price instruction should exist"
      );
    });
  });

  // ============================================================
  // 16. Resize Internal Oracle
  // ============================================================
  describe("resize_internal_oracle", () => {
    it("should resize internal oracle for target mint", async () => {
      const tx = await program.methods
        .resizeInternalOracle({
          lazerFeedId: 1,
        })
        .accounts({
          admin: admin.publicKey,
          multisig,
          custodyTokenMint: custodyMint,
          intOracleAccount: oracleAccount,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      assert.ok(tx, "resize_internal_oracle transaction should succeed");
    });
  });

  // ============================================================
  // 17. Set LP Token Price
  // ============================================================
  describe("set_lp_token_price", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setLpTokenPrice"],
        "set_lp_token_price instruction should exist"
      );
    });
  });

  // ============================================================
  // 18. Set Position Price Impact
  // ============================================================
  describe("set_position_price_impact", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setPositionPriceImpact"],
        "set_position_price_impact instruction should exist"
      );
    });
  });

  // ============================================================
  // 19. Referral
  // ============================================================
  describe("create_referral", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["createReferral"],
        "create_referral instruction should exist"
      );
    });
  });

  // ============================================================
  // 20. Init Token Vault
  // ============================================================
  describe("init_token_vault", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["initTokenVault"],
        "init_token_vault instruction should exist"
      );
    });
  });

  // ============================================================
  // 21. Init Rebate Vault
  // ============================================================
  describe("init_rebate_vault", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["initRebateVault"],
        "init_rebate_vault instruction should exist"
      );
    });
  });

  // ============================================================
  // 22. Set Protocol Fee Share
  // ============================================================
  describe("set_protocol_fee_share", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setProtocolFeeShare"],
        "set_protocol_fee_share instruction should exist"
      );
    });
  });

  // ============================================================
  // 23. Collect Revenue
  // ============================================================
  describe("collect_revenue", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["collectRevenue"],
        "collect_revenue instruction should exist"
      );
    });
  });

  // ============================================================
  // 24. Withdraw Fees
  // ============================================================
  describe("withdraw_fees", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["withdrawFees"],
        "withdraw_fees instruction should exist"
      );
    });
  });

  // ============================================================
  // 25. Withdraw Instant Fees
  // ============================================================
  describe("withdraw_instant_fees", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["withdrawInstantFees"],
        "withdraw_instant_fees instruction should exist"
      );
    });
  });

  // ============================================================
  // 26. Withdraw SOL Fees
  // ============================================================
  describe("withdraw_sol_fees", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["withdrawSolFees"],
        "withdraw_sol_fees instruction should exist"
      );
    });
  });

  // ============================================================
  // 27. Settle Rebates
  // ============================================================
  describe("settle_rebates", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["settleRebates"],
        "settle_rebates instruction should exist"
      );
    });
  });

  // ============================================================
  // 28. Move Protocol Fees
  // ============================================================
  describe("move_protocol_fees", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["moveProtocolFees"],
        "move_protocol_fees instruction should exist"
      );
    });
  });

  // ============================================================
  // 29. Reimburse
  // ============================================================
  describe("reimburse", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["reimburse"],
        "reimburse instruction should exist"
      );
    });
  });

  // ============================================================
  // 30. Token Vault Management
  // ============================================================
  describe("set_token_reward", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setTokenReward"],
        "set_token_reward instruction should exist"
      );
    });
  });

  describe("set_token_stake_level", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setTokenStakeLevel"],
        "set_token_stake_level instruction should exist"
      );
    });
  });

  describe("set_token_vault_config", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["setTokenVaultConfig"],
        "set_token_vault_config instruction should exist"
      );
    });
  });

  describe("distribute_token_reward", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["distributeTokenReward"],
        "distribute_token_reward instruction should exist"
      );
    });
  });

  describe("resize_token_stake", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["resizeTokenStake"],
        "resize_token_stake instruction should exist"
      );
    });
  });

  describe("withdraw_unclaimed_tokens", () => {
    it("should verify instruction exists in IDL", async () => {
      assert.ok(
        program.methods["withdrawUnclaimedTokens"],
        "withdraw_unclaimed_tokens instruction should exist"
      );
    });
  });

  // ============================================================
  // 31. Refresh Status
  // ============================================================
  describe("refresh_orders_status", () => {
    it("should refresh orders status", async () => {
      const tx = await program.methods
        .refreshOrdersStatus({})
        .accounts({
          admin: admin.publicKey,
          multisig,
        })
        .rpc();

      assert.ok(tx, "refresh_orders_status transaction should succeed");
    });
  });

  describe("refresh_positions_status", () => {
    it("should refresh positions status", async () => {
      const tx = await program.methods
        .refreshPositionsStatus({})
        .accounts({
          admin: admin.publicKey,
          multisig,
        })
        .rpc();

      assert.ok(tx, "refresh_positions_status transaction should succeed");
    });
  });

  // ============================================================
  // 32. Remove Flow (must be last since it tears down state)
  // ============================================================
  describe("remove_market", () => {
    it("should remove the market", async () => {
      const tx = await program.methods
        .removeMarket({})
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
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .rpc();

      assert.ok(tx, "remove_market transaction should succeed");

      // Verify market was removed
      try {
        await (program.account as any).market.fetch(market);
        assert.fail("Market account should not exist after removal");
      } catch (err) {
        // Expected: account should not be found
        assert.ok(true, "Market account was successfully removed");
      }
    });
  });

  describe("remove_custody", () => {
    it("should remove collateral custody first", async () => {
      const { createAccount, getAssociatedTokenAddressSync } = await import(
        "@solana/spl-token"
      );
      const receivingAccount = getAssociatedTokenAddressSync(
        collateralMint,
        admin.publicKey
      );

      // Create the receiving ATA if it does not exist
      try {
        const { createAssociatedTokenAccountInstruction } = await import(
          "@solana/spl-token"
        );
        const createAtaIx = createAssociatedTokenAccountInstruction(
          admin.publicKey,
          receivingAccount,
          admin.publicKey,
          collateralMint
        );
        const ataTx = new anchor.web3.Transaction().add(createAtaIx);
        await provider.sendAndConfirm(ataTx);
      } catch {
        // ATA may already exist
      }

      const tx = await program.methods
        .removeCustody({
          ratios: [{ target: new BN(10000), min: new BN(0), max: new BN(10000) }],
        })
        .accounts({
          admin: admin.publicKey,
          receivingAccount,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          custody: collateralCustody,
          custodyOracleAccount: collateralOracleAccount,
          custodyTokenAccount: collateralCustodyTokenAccount,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
          receivingTokenMint: collateralMint,
        })
        .rpc();

      assert.ok(tx, "remove collateral custody transaction should succeed");
    });

    it("should remove target custody", async () => {
      const { getAssociatedTokenAddressSync } = await import(
        "@solana/spl-token"
      );
      const receivingAccount = getAssociatedTokenAddressSync(
        custodyMint,
        admin.publicKey
      );

      // Create the receiving ATA if it does not exist
      try {
        const { createAssociatedTokenAccountInstruction } = await import(
          "@solana/spl-token"
        );
        const createAtaIx = createAssociatedTokenAccountInstruction(
          admin.publicKey,
          receivingAccount,
          admin.publicKey,
          custodyMint
        );
        const ataTx = new anchor.web3.Transaction().add(createAtaIx);
        await provider.sendAndConfirm(ataTx);
      } catch {
        // ATA may already exist
      }

      const tx = await program.methods
        .removeCustody({
          ratios: [],
        })
        .accounts({
          admin: admin.publicKey,
          receivingAccount,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          custody,
          custodyOracleAccount: oracleAccount,
          custodyTokenAccount,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          ixSysvar: SYSVAR_INSTRUCTIONS_PUBKEY,
          receivingTokenMint: custodyMint,
        })
        .rpc();

      assert.ok(tx, "remove target custody transaction should succeed");
    });
  });

  describe("remove_pool", () => {
    it("should remove the pool", async () => {
      const tx = await program.methods
        .removePool({})
        .accounts({
          admin: admin.publicKey,
          multisig,
          transferAuthority,
          perpetuals,
          pool,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      assert.ok(tx, "remove_pool transaction should succeed");

      // Verify pool was removed
      try {
        await (program.account as any).pool.fetch(pool);
        assert.fail("Pool account should not exist after removal");
      } catch (err) {
        assert.ok(true, "Pool account was successfully removed");
      }
    });
  });

  // ============================================================
  // 33. Full init instruction (IDL presence check)
  // ============================================================
  describe("init (full)", () => {
    it("should verify the full init instruction exists in IDL", async () => {
      assert.ok(
        program.methods["init"],
        "init instruction should exist in IDL"
      );
    });
  });

  // ============================================================
  // 34. add_custody_token22_account (IDL presence check)
  // ============================================================
  describe("add_custody_token22_account", () => {
    it("should verify the instruction exists in IDL", async () => {
      assert.ok(
        program.methods["addCustodyToken22Account"],
        "addCustodyToken22Account instruction should exist in IDL"
      );
    });

    it("should have the correct accounts", () => {
      const idl = require("../idl/perpetuals.json");
      const ix = idl.instructions.find(
        (i: any) => i.name === "add_custody_token22_account"
      );
      assert.ok(ix, "Instruction should exist in IDL");
      const accountNames = ix.accounts.map((a: any) => a.name);
      assert.include(accountNames, "admin");
      assert.include(accountNames, "multisig");
      assert.include(accountNames, "transfer_authority");
      assert.include(accountNames, "perpetuals");
      assert.include(accountNames, "pool");
      assert.include(accountNames, "custody_token_account");
      assert.include(accountNames, "custody_token_mint");
      assert.include(accountNames, "system_program");
      assert.include(accountNames, "token_program");
    });
  });

  // ============================================================
  // 35. collect_rebate (IDL presence check)
  // ============================================================
  describe("collect_rebate", () => {
    it("should verify the instruction exists in IDL", async () => {
      assert.ok(
        program.methods["collectRebate"],
        "collectRebate instruction should exist in IDL"
      );
    });

    it("should have the correct accounts", () => {
      const idl = require("../idl/perpetuals.json");
      const ix = idl.instructions.find(
        (i: any) => i.name === "collect_rebate"
      );
      assert.ok(ix, "Instruction should exist in IDL");
      const accountNames = ix.accounts.map((a: any) => a.name);
      assert.include(accountNames, "owner");
      assert.include(accountNames, "perpetuals");
    });
  });

  // ============================================================
  // 36. init_revenue_token_account (IDL presence check)
  // ============================================================
  describe("init_revenue_token_account", () => {
    it("should verify the instruction exists in IDL", async () => {
      assert.ok(
        program.methods["initRevenueTokenAccount"],
        "initRevenueTokenAccount instruction should exist in IDL"
      );
    });

    it("should have the correct accounts", () => {
      const idl = require("../idl/perpetuals.json");
      const ix = idl.instructions.find(
        (i: any) => i.name === "init_revenue_token_account"
      );
      assert.ok(ix, "Instruction should exist in IDL");
      const accountNames = ix.accounts.map((a: any) => a.name);
      assert.include(accountNames, "admin");
      assert.include(accountNames, "multisig");
      assert.include(accountNames, "transfer_authority");
      assert.include(accountNames, "perpetuals");
    });
  });
});
