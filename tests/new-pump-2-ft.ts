import {
  AccountMeta,
  PublicKey,
  SystemProgram,
  TransactionInstruction,
} from "@solana/web3.js";
import BN from "bn.js";
import { NewPump2 } from "../target/types/new_pump_2";
import { Program } from "@coral-xyz/anchor";
import {
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

export const PROGRAM_ID = new PublicKey(
  "3uYAyGaLCPnd6KuRfrvuzgKRoqS62vk11QY6LZsbpapP"
);

export const TOKEN_METADATA_PROGRAM_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);

export const programConfigPdaAddress = (programId: PublicKey = PROGRAM_ID) =>
  PublicKey.findProgramAddressSync(
    [Buffer.from("program_config")],
    programId
  )[0];

export const feeRecipientPdaAddress = (programId: PublicKey = PROGRAM_ID) =>
  PublicKey.findProgramAddressSync(
    [Buffer.from("fee_recipient")],
    programId
  )[0];

export const quoteTokenInfoPdaAddress = (
  quoteMint: PublicKey,
  programId: PublicKey = PROGRAM_ID
) =>
  PublicKey.findProgramAddressSync(
    [Buffer.from("quote_token_info"), quoteMint.toBuffer()],
    programId
  )[0];

export const feeRecipientQuotePdaAddress = (
  quoteMint: PublicKey,
  programId: PublicKey = PROGRAM_ID
) =>
  PublicKey.findProgramAddressSync(
    [Buffer.from("fee_recipient_quote"), quoteMint.toBuffer()],
    programId
  )[0];

export const metadataPdaAddress = (
  mint: PublicKey,
  tokenMetadataProgramId: PublicKey = TOKEN_METADATA_PROGRAM_ID
) =>
  PublicKey.findProgramAddressSync(
    [
      Buffer.from("metadata"),
      tokenMetadataProgramId.toBuffer(),
      mint.toBuffer(),
    ],
    tokenMetadataProgramId
  )[0];

export const bondingCurvePdaAddress = (
  quoteMint: PublicKey,
  baseMint: PublicKey,
  programId: PublicKey = PROGRAM_ID
) =>
  PublicKey.findProgramAddressSync(
    [Buffer.from("bonding_curve"), quoteMint.toBuffer(), baseMint.toBuffer()],
    programId
  )[0];

export const bondingCurveQuotePdaAddress = (
  bondingCurve: PublicKey,
  programId: PublicKey = PROGRAM_ID
) =>
  PublicKey.findProgramAddressSync(
    [Buffer.from("bonding_curve_quote"), bondingCurve.toBuffer()],
    programId
  )[0];

export const bondingCurveBasePdaAddress = (
  bondingCurve: PublicKey,
  programId: PublicKey = PROGRAM_ID
) =>
  PublicKey.findProgramAddressSync(
    [Buffer.from("bonding_curve_base"), bondingCurve.toBuffer()],
    programId
  )[0];

export const eventAuthorityPdaAddress = (programId: PublicKey = PROGRAM_ID) =>
  PublicKey.findProgramAddressSync(
    [Buffer.from("__event_authority")],
    programId
  )[0];

interface InitializeConfigArgs {
  platform: PublicKey;
  baseMinSupply: BN;
  baseMaxSupply: BN;
  createFee: BN;
}
export function initializeConfigIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  args: InitializeConfigArgs
): Promise<TransactionInstruction> {
  return program.methods
    .initializeConfig(args)
    .accountsStrict({
      admin,
      programConfig: programConfigPdaAddress(),
      feeRecipient: feeRecipientPdaAddress(),
      systemProgram: SystemProgram.programId,
    })
    .instruction();
}

interface UpdateConfigArgs {
  param: number;
  value: BN;
}
export function updateConfigIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  args: UpdateConfigArgs,
  newAdmin?: PublicKey,
  newPlatform?: PublicKey
): Promise<TransactionInstruction> {
  const remainingAccounts: AccountMeta[] = [];

  if (newAdmin) {
    remainingAccounts.push({
      pubkey: newAdmin,
      isSigner: false,
      isWritable: false,
    });
  }

  if (newPlatform) {
    remainingAccounts.push({
      pubkey: newPlatform,
      isSigner: false,
      isWritable: false,
    });
  }

  return program.methods
    .updateConfig(args)
    .accountsStrict({
      admin,
      programConfig: programConfigPdaAddress(),
    })
    .remainingAccounts(remainingAccounts)
    .instruction();
}

// interface AddQuoteTokenArgs {
//   target: BN;
//   defaultInitVirtualQuoteReserves: BN;
//   defaultInitVirtualBaseReserves: BN;
// }
export function addQuoteTokenIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  quoteMint: PublicKey
  // args: AddQuoteTokenArgs
): Promise<TransactionInstruction> {
  return program.methods
    .addQuoteToken()
    .accountsStrict({
      admin,
      programConfig: programConfigPdaAddress(),
      quoteMint,
      quoteInfo: quoteTokenInfoPdaAddress(quoteMint),
      feeRecipientQuote: feeRecipientQuotePdaAddress(quoteMint),
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
    })
    .instruction();
}

interface UpdateQuoteTokenArgs {
  param: number;
  value: BN;
}
export function updateQuoteTokenIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  quoteMint: PublicKey,
  args: UpdateQuoteTokenArgs
): Promise<TransactionInstruction> {
  return program.methods
    .updateQuoteToken(args)
    .accountsStrict({
      admin,
      programConfig: programConfigPdaAddress(),
      quoteMint,
      quoteInfo: quoteTokenInfoPdaAddress(quoteMint),
    })
    .instruction();
}

interface CreateArgs {
  name: string;
  symbol: string;
  uri: string;
  supply: BN;
  target: BN;
  initVirtualQuoteReserves: BN;
  initVirtualBaseReserves: BN;
  feeBps: BN;
}
export function createIx(
  program: Program<NewPump2>,
  user: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey,
  args: CreateArgs
): Promise<TransactionInstruction> {
  const bondingCurve = bondingCurvePdaAddress(quoteMint, baseMint);
  return program.methods
    .create(args)
    .accountsStrict({
      user,
      programConfig: programConfigPdaAddress(),
      feeRecipient: feeRecipientPdaAddress(),
      quoteMint,
      quoteInfo: quoteTokenInfoPdaAddress(quoteMint),
      baseMint,
      metadata: metadataPdaAddress(baseMint),
      bondingCurve,
      bondingCurveQuote: bondingCurveQuotePdaAddress(bondingCurve),
      bondingCurveBase: bondingCurveBasePdaAddress(bondingCurve),
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID,
      eventAuthority: eventAuthorityPdaAddress(),
      program: PROGRAM_ID,
    })
    .instruction();
}

interface BuyArgs {
  quoteCost: BN;
  minBaseAmount: BN;
}
export function buyIx(
  program: Program<NewPump2>,
  user: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey,
  args: BuyArgs
): Promise<TransactionInstruction> {
  const bondingCurve = bondingCurvePdaAddress(quoteMint, baseMint);
  return program.methods
    .buy(args)
    .accountsStrict({
      user,
      quoteMint,
      quoteInfo: quoteTokenInfoPdaAddress(quoteMint),
      feeRecipientQuote: feeRecipientQuotePdaAddress(quoteMint),
      baseMint,
      bondingCurve,
      bondingCurveQuote: bondingCurveQuotePdaAddress(bondingCurve),
      bondingCurveBase: bondingCurveBasePdaAddress(bondingCurve),
      userQuoteAccount: getAssociatedTokenAddressSync(quoteMint, user),
      userBaseAccount: getAssociatedTokenAddressSync(baseMint, user),
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      eventAuthority: eventAuthorityPdaAddress(),
      program: PROGRAM_ID,
    })
    .instruction();
}

interface SellArgs {
  baseCost: BN;
  minQuoteAmount: BN;
}
export function sellIx(
  program: Program<NewPump2>,
  user: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey,
  args: SellArgs
): Promise<TransactionInstruction> {
  const bondingCurve = bondingCurvePdaAddress(quoteMint, baseMint);
  return program.methods
    .sell(args)
    .accountsStrict({
      user,
      quoteMint,
      quoteInfo: quoteTokenInfoPdaAddress(quoteMint),
      feeRecipientQuote: feeRecipientQuotePdaAddress(quoteMint),
      baseMint,
      bondingCurve,
      bondingCurveQuote: bondingCurveQuotePdaAddress(bondingCurve),
      bondingCurveBase: bondingCurveBasePdaAddress(bondingCurve),
      userQuoteAccount: getAssociatedTokenAddressSync(quoteMint, user),
      userBaseAccount: getAssociatedTokenAddressSync(baseMint, user),
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      eventAuthority: eventAuthorityPdaAddress(),
      program: PROGRAM_ID,
    })
    .instruction();
}

export function permitIx(
  program: Program<NewPump2>,
  user: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey
): Promise<TransactionInstruction> {
  return program.methods
    .permit()
    .accountsStrict({
      user,
      quoteMint,
      quoteInfo: quoteTokenInfoPdaAddress(quoteMint),
      baseMint,
      bondingCurve: bondingCurvePdaAddress(quoteMint, baseMint),
    })
    .instruction();
}

export function withdrawIx(
  program: Program<NewPump2>,
  platform: PublicKey,
  quoteMint: PublicKey,
  baseMint: PublicKey
): Promise<TransactionInstruction> {
  const bondingCurve = bondingCurvePdaAddress(quoteMint, baseMint);
  return program.methods
    .withdraw()
    .accountsStrict({
      platform,
      programConfig: programConfigPdaAddress(),
      quoteMint,
      quoteInfo: quoteTokenInfoPdaAddress(quoteMint),
      baseMint,
      bondingCurve,
      bondingCurveQuote: bondingCurveQuotePdaAddress(bondingCurve),
      bondingCurveBase: bondingCurveBasePdaAddress(bondingCurve),
      platformQuoteAccount: getAssociatedTokenAddressSync(quoteMint, platform),
      platformBaseAccount: getAssociatedTokenAddressSync(baseMint, platform),
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      eventAuthority: eventAuthorityPdaAddress(),
      program: PROGRAM_ID,
    })
    .instruction();
}

export function collectCreateFeeIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  acceptor: PublicKey,
  collectAmount: BN
): Promise<TransactionInstruction> {
  return program.methods
    .collectCreateFee(collectAmount)
    .accountsStrict({
      admin,
      programConfig: programConfigPdaAddress(),
      feeRecipient: feeRecipientPdaAddress(),
      acceptor,
      systemProgram: SystemProgram.programId,
    })
    .instruction();
}

export function collectTradeFeeIx(
  program: Program<NewPump2>,
  admin: PublicKey,
  acceptor: PublicKey,
  quoteMint: PublicKey,
  collectAmount: BN
): Promise<TransactionInstruction> {
  return program.methods
    .collectTradeFee(collectAmount)
    .accountsStrict({
      admin,
      programConfig: programConfigPdaAddress(),
      quoteMint,
      quoteInfo: quoteTokenInfoPdaAddress(quoteMint),
      feeRecipientQuote: feeRecipientQuotePdaAddress(quoteMint),
      acceptor,
      acceptorQuoteAccount: getAssociatedTokenAddressSync(quoteMint, acceptor),
      systemProgram: SystemProgram.programId,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
    })
    .instruction();
}
