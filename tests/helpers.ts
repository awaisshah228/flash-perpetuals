import * as anchor from "@coral-xyz/anchor";
import type { Program } from "@coral-xyz/anchor";
const { BN } = anchor;
import {
  Keypair,
  PublicKey,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
  SYSVAR_INSTRUCTIONS_PUBKEY,
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  createMint,
  createAccount,
  mintTo,
  getAssociatedTokenAddressSync,
  createAssociatedTokenAccountInstruction,
  ASSOCIATED_TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

// Program ID from Anchor.toml
export const PERPETUALS_PROGRAM_ID = new PublicKey(
  "FLASH6Lo6h3iasJKWDs2F8TkW2UKf3s15C8PMGuVfgBn"
);

// Metaplex Token Metadata Program
export const METADATA_PROGRAM_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);

// ---- PDA Derivation Helpers ----

export function findPerpetualsPda(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("perpetuals")],
    programId
  );
}

export function findMultisigPda(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("multisig")],
    programId
  );
}

export function findTransferAuthorityPda(
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("transfer_authority")],
    programId
  );
}

export function findPoolPda(
  name: string,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("pool"), Buffer.from(name)],
    programId
  );
}

export function findCustodyPda(
  pool: PublicKey,
  mint: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("custody"), pool.toBuffer(), mint.toBuffer()],
    programId
  );
}

export function findCustodyTokenAccountPda(
  pool: PublicKey,
  mint: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("custody_token_account"),
      pool.toBuffer(),
      mint.toBuffer(),
    ],
    programId
  );
}

export function findMarketPda(
  pool: PublicKey,
  targetCustody: PublicKey,
  collateralCustody: PublicKey,
  side: "long" | "short",
  programId: PublicKey
): [PublicKey, number] {
  const sideBuffer = Buffer.from([side === "long" ? 1 : 2]);
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("market"),
      pool.toBuffer(),
      targetCustody.toBuffer(),
      collateralCustody.toBuffer(),
      sideBuffer,
    ],
    programId
  );
}

export function findPositionPda(
  owner: PublicKey,
  pool: PublicKey,
  market: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("position"),
      owner.toBuffer(),
      pool.toBuffer(),
      market.toBuffer(),
    ],
    programId
  );
}

export function findOrderPda(
  owner: PublicKey,
  pool: PublicKey,
  market: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("order"),
      owner.toBuffer(),
      pool.toBuffer(),
      market.toBuffer(),
    ],
    programId
  );
}

export function findFlpStakePda(
  owner: PublicKey,
  pool: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("stake"), owner.toBuffer(), pool.toBuffer()],
    programId
  );
}

export function findLpTokenMintPda(
  pool: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("lp_token_mint"), pool.toBuffer()],
    programId
  );
}

export function findCompoundingTokenMintPda(
  pool: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("compounding_token_mint"), pool.toBuffer()],
    programId
  );
}

export function findCompoundingVaultPda(
  pool: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("compounding_vault"), pool.toBuffer()],
    programId
  );
}

export function findStakedLpVaultPda(
  pool: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("staked_lp_token_account"), pool.toBuffer()],
    programId
  );
}

export function findTokenVaultPda(
  tokenMint: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("token_vault"), tokenMint.toBuffer()],
    programId
  );
}

export function findTokenStakePda(
  owner: PublicKey,
  tokenVault: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("token_stake"), owner.toBuffer(), tokenVault.toBuffer()],
    programId
  );
}

export function findRebateVaultPda(
  rebateMint: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("rebate_vault"), rebateMint.toBuffer()],
    programId
  );
}

export function findProtocolVaultPda(
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("protocol_vault")],
    programId
  );
}

export function findReferralPda(
  owner: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("referral"), owner.toBuffer()],
    programId
  );
}

export function findWhitelistPda(
  owner: PublicKey,
  pool: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("whitelist"), owner.toBuffer(), pool.toBuffer()],
    programId
  );
}

export function findMetadataPda(mint: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("metadata"),
      METADATA_PROGRAM_ID.toBuffer(),
      mint.toBuffer(),
    ],
    METADATA_PROGRAM_ID
  );
}

export function findEventAuthorityPda(
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("__event_authority")],
    programId
  );
}

export function findCustomOraclePda(
  custodyMint: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("oracle_account"), custodyMint.toBuffer()],
    programId
  );
}

export function findFeeDistributionPda(
  pool: PublicKey,
  custody: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("fee_distribution_token_account"),
      pool.toBuffer(),
      custody.toBuffer(),
    ],
    programId
  );
}

// ---- Default Config Helpers ----

export function defaultPermissions() {
  return {
    allowSwap: true,
    allowAddLiquidity: true,
    allowRemoveLiquidity: true,
    allowOpenPosition: true,
    allowClosePosition: true,
    allowCollateralWithdrawal: true,
    allowSizeChange: true,
    allowLiquidation: true,
    allowLpStaking: true,
    allowFeeDistribution: true,
    allowUngatedTrading: true,
    allowFeeDiscounts: true,
    allowReferralRebates: true,
  };
}

export function defaultMarketPermissions() {
  return {
    allowOpenPosition: true,
    allowClosePosition: true,
    allowCollateralWithdrawal: true,
    allowSizeChange: true,
  };
}

export function defaultOracleParams(
  intOracleAccount: PublicKey,
  extOracleAccount?: PublicKey
) {
  return {
    intOracleAccount,
    extOracleAccount: extOracleAccount || intOracleAccount,
    oracleType: { custom: {} },
    maxDivergenceBps: new BN(10_000),
    maxConfBps: new BN(10_000),
    maxPriceAgeSec: 120,
    maxBackupAgeSec: 120,
  };
}

export function defaultPricingParams() {
  return {
    tradeSpreadMin: new BN(0),
    tradeSpreadMax: new BN(0),
    swapSpread: new BN(0),
    minInitLeverage: 10_000, // 1x
    minInitDegenLeverage: 10_000,
    maxInitLeverage: 1_000_000, // 100x
    maxInitDegenLeverage: 1_000_000,
    maxLeverage: 1_000_000,
    maxDegenLeverage: 1_000_000,
    minCollateralUsd: 0,
    minDegenCollateralUsd: 0,
    delaySeconds: new BN(0),
    maxUtilization: 10_000,
    degenPositionFactor: 0,
    degenExposureFactor: 0,
    maxPositionSizeUsd: new BN(1_000_000_000_000),
    maxExposureUsd: new BN(1_000_000_000_000),
  };
}

export function defaultRatioFees() {
  return {
    minFee: new BN(10),
    targetFee: new BN(20),
    maxFee: new BN(30),
  };
}

export function defaultFees() {
  return {
    mode: { linear: {} },
    swapIn: defaultRatioFees(),
    swapOut: defaultRatioFees(),
    stableSwapIn: defaultRatioFees(),
    stableSwapOut: defaultRatioFees(),
    addLiquidity: defaultRatioFees(),
    removeLiquidity: defaultRatioFees(),
    openPosition: new BN(10),
    closePosition: new BN(10),
    volatility: new BN(0),
  };
}

export function defaultBorrowRate() {
  return {
    baseRate: new BN(0),
    slope1: new BN(80_000),
    slope2: new BN(120_000),
    optimalUtilization: new BN(800_000_000),
  };
}

export function defaultTokenRatios() {
  return {
    target: new BN(5000),
    min: new BN(1000),
    max: new BN(9000),
  };
}

export function defaultOraclePrice(price: number = 100_000_000) {
  return {
    price: new BN(price),
    exponent: -6,
  };
}

export function defaultVoltageMultiplier() {
  return {
    volume: new BN(10_000),
    rewards: new BN(10_000),
    rebates: new BN(10_000),
  };
}

// ---- Test Context ----

export interface TestContext {
  provider: anchor.AnchorProvider;
  program: Program;
  admin: Keypair;
  user: Keypair;
  perpetuals: PublicKey;
  multisig: PublicKey;
  transferAuthority: PublicKey;
  eventAuthority: PublicKey;
  pool: PublicKey;
  poolName: string;
  lpTokenMint: PublicKey;
  custodyMint: PublicKey;
  custody: PublicKey;
  custodyTokenAccount: PublicKey;
  oracleAccount: PublicKey;
  collateralMint: PublicKey;
  collateralCustody: PublicKey;
  collateralCustodyTokenAccount: PublicKey;
  collateralOracleAccount: PublicKey;
  market: PublicKey;
}

export async function setupTestContext(
  program: Program
): Promise<TestContext> {
  const provider = anchor.AnchorProvider.env();
  const admin = (provider.wallet as any).payer;
  const user = Keypair.generate();

  // Airdrop SOL to user
  const sig = await provider.connection.requestAirdrop(
    user.publicKey,
    10 * anchor.web3.LAMPORTS_PER_SOL
  );
  await provider.connection.confirmTransaction(sig);

  const programId = program.programId;

  const [perpetuals] = findPerpetualsPda(programId);
  const [multisig] = findMultisigPda(programId);
  const [transferAuthority] = findTransferAuthorityPda(programId);
  const [eventAuthority] = findEventAuthorityPda(programId);

  const poolName = "test-pool";
  const [pool] = findPoolPda(poolName, programId);
  const [lpTokenMint] = findLpTokenMintPda(pool, programId);

  // Create test token mints
  const custodyMint = await createMint(
    provider.connection,
    admin,
    admin.publicKey,
    null,
    6
  );

  const collateralMint = await createMint(
    provider.connection,
    admin,
    admin.publicKey,
    null,
    6
  );

  const [custody] = findCustodyPda(pool, custodyMint, programId);
  const [custodyTokenAccount] = findCustodyTokenAccountPda(
    pool,
    custodyMint,
    programId
  );
  const [oracleAccount] = findCustomOraclePda(custodyMint, programId);

  const [collateralCustody] = findCustodyPda(
    pool,
    collateralMint,
    programId
  );
  const [collateralCustodyTokenAccount] = findCustodyTokenAccountPda(
    pool,
    collateralMint,
    programId
  );
  const [collateralOracleAccount] = findCustomOraclePda(
    collateralMint,
    programId
  );

  const [market] = findMarketPda(
    pool,
    custody,
    collateralCustody,
    "long",
    programId
  );

  return {
    provider,
    program,
    admin,
    user,
    perpetuals,
    multisig,
    transferAuthority,
    eventAuthority,
    pool,
    poolName,
    lpTokenMint,
    custodyMint,
    custody,
    custodyTokenAccount,
    oracleAccount,
    collateralMint,
    collateralCustody,
    collateralCustodyTokenAccount,
    collateralOracleAccount,
    market,
  };
}
