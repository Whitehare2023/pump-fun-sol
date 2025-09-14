import {
  Connection,
  PublicKey,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
  TransactionInstruction,
} from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
import { RaydiumCpSwap } from "../idls/raydium_cp_swap_dev";
import BN from "bn.js";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountInstruction,
  createBurnInstruction,
  createCloseAccountInstruction,
  createSyncNativeInstruction,
  getAccount,
  getAssociatedTokenAddressSync,
  getMint,
  NATIVE_MINT,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import {
  DEVNET_PROGRAM_ID,
  Raydium,
  TxVersion,
} from "@raydium-io/raydium-sdk-v2";

// The raydium cp swap program is on the devnet
export const RAYDIUM_CP_SWAP_PROGRAM = new PublicKey(
  "CPMDWBwJDtYax9qW7AyRuVC19Cc4L4Vcy4n2BHAbHkCW"
);

// Create pool on the raydium fee reveier devnet
export const CREATE_POOL_FEE_REVEIER = new PublicKey(
  "G11FKBRaAkHAKuLCgLM6K6NUc9rTjPAznRCjZifrTQe2"
);

const AMM_CONFIG_SEED = Buffer.from(
  anchor.utils.bytes.utf8.encode("amm_config")
);
const POOL_AUTH_SEED = Buffer.from(
  anchor.utils.bytes.utf8.encode("vault_and_lp_mint_auth_seed")
);
const POOL_SEED = Buffer.from(anchor.utils.bytes.utf8.encode("pool"));
const POOL_LPMINT_SEED = Buffer.from(
  anchor.utils.bytes.utf8.encode("pool_lp_mint")
);
const POOL_VAULT_SEED = Buffer.from(
  anchor.utils.bytes.utf8.encode("pool_vault")
);
const ORACLE_SEED = Buffer.from(anchor.utils.bytes.utf8.encode("observation"));

function u16ToBytes(num: number) {
  const arr = new ArrayBuffer(2);
  const view = new DataView(arr);
  view.setUint16(0, num, true);
  return new Uint8Array(arr);
}

function getAmmConfigAddress(
  index: number,
  programId: PublicKey
): [PublicKey, number] {
  const [address, bump] = PublicKey.findProgramAddressSync(
    [AMM_CONFIG_SEED, u16ToBytes(index)],
    programId
  );
  return [address, bump];
}

function getAuthAddress(programId: PublicKey): [PublicKey, number] {
  const [address, bump] = PublicKey.findProgramAddressSync(
    [POOL_AUTH_SEED],
    programId
  );
  return [address, bump];
}

function getPoolAddress(
  ammConfig: PublicKey,
  tokenMint0: PublicKey,
  tokenMint1: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  const [address, bump] = PublicKey.findProgramAddressSync(
    [
      POOL_SEED,
      ammConfig.toBuffer(),
      tokenMint0.toBuffer(),
      tokenMint1.toBuffer(),
    ],
    programId
  );
  return [address, bump];
}

function getPoolLpMintAddress(
  poolState: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  const [address, bump] = PublicKey.findProgramAddressSync(
    [POOL_LPMINT_SEED, poolState.toBuffer()],
    programId
  );
  return [address, bump];
}

function getPoolVaultAddress(
  pool: PublicKey,
  vaultTokenMint: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  const [address, bump] = PublicKey.findProgramAddressSync(
    [POOL_VAULT_SEED, pool.toBuffer(), vaultTokenMint.toBuffer()],
    programId
  );
  return [address, bump];
}

function getOrcleAccountAddress(
  pool: PublicKey,
  programId: PublicKey
): [PublicKey, number] {
  const [address, bump] = PublicKey.findProgramAddressSync(
    [ORACLE_SEED, pool.toBuffer()],
    programId
  );
  return [address, bump];
}

async function checkPoolStateOnRaydiumCpSwap(
  raydiumCpSwapProgram: anchor.Program<RaydiumCpSwap>,
  quoteMint: PublicKey,
  baseMint: PublicKey
): Promise<boolean> {
  const [token0Mint, token1Mint] =
    baseMint < quoteMint ? [quoteMint, baseMint] : [baseMint, quoteMint];

  // PDA for raydium amm config
  const [ammConfigPDA] = getAmmConfigAddress(0, RAYDIUM_CP_SWAP_PROGRAM);
  const [poolStatePDA] = getPoolAddress(
    ammConfigPDA,
    token0Mint,
    token1Mint,
    RAYDIUM_CP_SWAP_PROGRAM
  );
  const poolInfo = await raydiumCpSwapProgram.account.poolState.fetchNullable(
    poolStatePDA
  );
  if (!poolInfo) {
    return true;
  }
  return false;
}

async function createPoolOnRaydiumCpSwap(
  raydiumCpSwapProgram: anchor.Program<RaydiumCpSwap>,
  connection: Connection,
  creator: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey,
  quoteAmount: BN
): Promise<{ instructions: TransactionInstruction[][]; lpMint: PublicKey }> {
  const creatorQuoteTokenAccount = getAssociatedTokenAddressSync(
    quoteMint,
    creator
  );
  const creatorBaseTokenAccount = getAssociatedTokenAddressSync(
    baseMint,
    creator
  );
  const creatorBaseAmount = (
    await getAccount(connection, creatorBaseTokenAccount)
  ).amount;

  const [token0Mint, token1Mint, initAmount0, initAmount1] =
    baseMint < quoteMint
      ? [quoteMint, baseMint, quoteAmount, creatorBaseAmount]
      : [baseMint, quoteMint, creatorBaseAmount, quoteAmount];
  // PDA for raydium amm config
  const [ammConfigPDA] = getAmmConfigAddress(0, RAYDIUM_CP_SWAP_PROGRAM);
  // PDA for raydium pool authority
  const [poolAuthority] = getAuthAddress(RAYDIUM_CP_SWAP_PROGRAM);
  const [poolStatePDA] = getPoolAddress(
    ammConfigPDA,
    token0Mint,
    token1Mint,
    RAYDIUM_CP_SWAP_PROGRAM
  );
  const [lpMintPDA] = getPoolLpMintAddress(
    poolStatePDA,
    RAYDIUM_CP_SWAP_PROGRAM
  );
  const [token0VaultPDA] = getPoolVaultAddress(
    poolStatePDA,
    token0Mint,
    RAYDIUM_CP_SWAP_PROGRAM
  );
  const [token1VaultPDA] = getPoolVaultAddress(
    poolStatePDA,
    token1Mint,
    RAYDIUM_CP_SWAP_PROGRAM
  );
  const [observationStatePDA] = getOrcleAccountAddress(
    poolStatePDA,
    RAYDIUM_CP_SWAP_PROGRAM
  );
  const initializeIx = await raydiumCpSwapProgram.methods
    .initialize(
      new BN(initAmount0.toString()),
      new BN(initAmount1.toString()),
      new BN(0)
    )
    .accountsStrict({
      creator,
      ammConfig: ammConfigPDA,
      authority: poolAuthority,
      poolState: poolStatePDA,
      token0Mint,
      token1Mint,
      lpMint: lpMintPDA,
      creatorToken0: getAssociatedTokenAddressSync(token0Mint, creator),
      creatorToken1: getAssociatedTokenAddressSync(token1Mint, creator),
      creatorLpToken: getAssociatedTokenAddressSync(lpMintPDA, creator),
      token0Vault: token0VaultPDA,
      token1Vault: token1VaultPDA,
      createPoolFee: CREATE_POOL_FEE_REVEIER,
      observationState: observationStatePDA,
      tokenProgram: TOKEN_PROGRAM_ID,
      token0Program: TOKEN_PROGRAM_ID,
      token1Program: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      systemProgram: SystemProgram.programId,
      rent: SYSVAR_RENT_PUBKEY,
    })
    .instruction();

  if (quoteMint === NATIVE_MINT) {
    const createWsolIx = createAssociatedTokenAccountInstruction(
      creator,
      creatorQuoteTokenAccount,
      creator,
      NATIVE_MINT
    );
    const transferSolIx = SystemProgram.transfer({
      fromPubkey: creator,
      toPubkey: creatorQuoteTokenAccount,
      lamports: BigInt(quoteAmount.toString()),
    });
    const syncIx = createSyncNativeInstruction(creatorQuoteTokenAccount);
    const closeWsolIx = createCloseAccountInstruction(
      creatorQuoteTokenAccount,
      creator,
      creator
    );
    return {
      instructions: [
        [createWsolIx, transferSolIx, syncIx, initializeIx, closeWsolIx],
      ],
      lpMint: lpMintPDA,
    };
  }

  return {
    instructions: [[initializeIx]],
    lpMint: lpMintPDA,
  };
}

async function createPoolOnRaydiumAmm(
  connection: Connection,
  owner: PublicKey,
  baseMint: PublicKey,
  quoteMint: PublicKey,
  quoteAmount: BN
): Promise<{ instructions: TransactionInstruction[][]; lpMint: PublicKey }> {
  const raydium = await Raydium.load({
    connection,
    owner,
    disableFeatureCheck: true,
    disableLoadToken: true,
    blockhashCommitment: "finalized",
  });

  const txVersion = TxVersion.LEGACY;

  const baseMintInfo = await getMint(connection, baseMint);
  const quoteMintInfo = await getMint(connection, quoteMint);

  const { extInfo: createMarketInfo, transactions: createMarketTransactions } =
    await raydium.marketV2.create({
      baseInfo: {
        mint: baseMint,
        decimals: baseMintInfo.decimals,
      },
      quoteInfo: {
        mint: quoteMint,
        decimals: quoteMintInfo.decimals,
      },
      lotSize: 1,
      tickSize: 0.01,
      dexProgramId: DEVNET_PROGRAM_ID.OPENBOOK_MARKET,
      txVersion,
    });

  let ixs1 = createMarketTransactions[0].instructions;

  let ix2 = createMarketTransactions[1].instructions;

  const marketId = createMarketInfo.address.marketId;

  const ownerBaseTokenAccount = getAssociatedTokenAddressSync(baseMint, owner);
  const ownerBaseAmount = (await getAccount(connection, ownerBaseTokenAccount))
    .amount;

  const { transaction: createPoolTransaction, extInfo: createPoolInfo } =
    await raydium.liquidity.createPoolV4({
      programId: DEVNET_PROGRAM_ID.AmmV4,
      marketInfo: {
        marketId,
        programId: DEVNET_PROGRAM_ID.OPENBOOK_MARKET,
      },
      baseMintInfo: {
        mint: baseMint,
        decimals: baseMintInfo.decimals,
      },
      quoteMintInfo: {
        mint: NATIVE_MINT,
        decimals: quoteMintInfo.decimals,
      },
      baseAmount: new BN(ownerBaseAmount.toString()),
      quoteAmount: quoteAmount,
      startTime: new BN(0),
      ownerInfo: {
        useSOLBalance: true,
      },
      associatedOnly: false,
      txVersion,
      feeDestinationId: DEVNET_PROGRAM_ID.FEE_DESTINATION_ID,
    });

  const ixs3 = createPoolTransaction.instructions;

  return {
    instructions: [ixs1, ix2, ixs3],
    lpMint: createPoolInfo.address.lpMint,
  };
}

export async function createLiquidityOnRaydiumIxs(
  raydiumCpSwapProgram: anchor.Program<RaydiumCpSwap>,
  connection: Connection,
  platform: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey,
  quoteAmount: BN
): Promise<{ ixs: TransactionInstruction[][]; lpMint: PublicKey }> {
  const checkFlag = await checkPoolStateOnRaydiumCpSwap(
    raydiumCpSwapProgram,
    quoteMint,
    baseMint
  );
  if (checkFlag) {
    let { instructions: ixs, lpMint } = await createPoolOnRaydiumCpSwap(
      raydiumCpSwapProgram,
      connection,
      platform,
      quoteMint,
      baseMint,
      quoteAmount
    );
    return { ixs, lpMint };
  }

  let { instructions: ixs, lpMint } = await createPoolOnRaydiumAmm(
    connection,
    platform,
    baseMint,
    quoteMint,
    quoteAmount
  );

  return { ixs, lpMint };
}

export async function burnAndCloseLpTokenIxs(
  connection: Connection,
  platform: PublicKey,
  lpMint: PublicKey
): Promise<TransactionInstruction[]> {
  const platformLpTokenAccount = getAssociatedTokenAddressSync(
    lpMint,
    platform
  );
  const platformLpTokenAmount = (
    await getAccount(connection, platformLpTokenAccount)
  ).amount;
  const burnIx = createBurnInstruction(
    platformLpTokenAccount,
    lpMint,
    platform,
    platformLpTokenAmount
  );
  const closeIx = createCloseAccountInstruction(
    platformLpTokenAccount,
    platform,
    platform
  );

  return [burnIx, closeIx];
}
