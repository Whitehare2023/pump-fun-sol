import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { NewPump2 } from "../target/types/new_pump_2";
import {
  addQuoteTokenIx,
  buyIx,
  collectCreateFeeIx,
  collectTradeFeeIx,
  createIx,
  initializeConfigIx,
  permitIx,
  sellIx,
  updateConfigIx,
  updateQuoteTokenIx,
  withdrawIx,
} from "./new-pump-2-ft";
import {
  loadKeypair,
  loadProgramIdl,
  sendAndConfirmOptimalTransaction,
  sendTransactionWithoutConfirm,
} from "./utils";
import { Keypair, LAMPORTS_PER_SOL, SystemProgram } from "@solana/web3.js";
import BN from "bn.js";
import { NATIVE_MINT } from "@solana/spl-token";
import {
  burnAndCloseLpTokenIxs,
  createLiquidityOnRaydiumIxs,
  RAYDIUM_CP_SWAP_PROGRAM,
} from "./raydium";
import { RaydiumCpSwap } from "../idls/raydium_cp_swap_dev";
import { delay } from "bluebird";

describe("new-pump-2", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.NewPump2 as Program<NewPump2>;
  const owner = anchor.Wallet.local().payer;
  const connection = anchor.getProvider().connection;

  const admin = loadKeypair("./keys/admin.json");
  const platform = loadKeypair("./keys/platform.json");
  const user = loadKeypair("./keys/user.json");
  const acceptor = loadKeypair("./keys/acceptor.json");

  const mint = new Keypair();

  const raydiumCpSwapProgram: anchor.Program<RaydiumCpSwap> =
    new anchor.Program(
      loadProgramIdl("./idls/raydium_cp_swap_dev.json"),
      RAYDIUM_CP_SWAP_PROGRAM,
      provider
    );

  before(async () => {
    await delay(500);
    const transferAdminIx = SystemProgram.transfer({
      fromPubkey: owner.publicKey,
      toPubkey: admin.publicKey,
      lamports: 1 * LAMPORTS_PER_SOL,
    });
    const transferPlatformIx = SystemProgram.transfer({
      fromPubkey: owner.publicKey,
      toPubkey: platform.publicKey,
      lamports: 1 * LAMPORTS_PER_SOL,
    });
    const transferUserIx = SystemProgram.transfer({
      fromPubkey: owner.publicKey,
      toPubkey: user.publicKey,
      lamports: 200 * LAMPORTS_PER_SOL,
    });
    const transferSig = await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [transferAdminIx, transferPlatformIx, transferUserIx],
      payer: owner,
    });
    console.log(`Transfer sol: ${transferSig}`);
  });

  it("Initializes the program config", async () => {
    const ix = await initializeConfigIx(program, admin.publicKey, {
      platform: platform.publicKey,
      baseMinSupply: new BN(1 * Math.pow(10, 8)).mul(new BN(Math.pow(10, 6))),
      baseMaxSupply: new BN(1 * Math.pow(10, 11)).mul(new BN(Math.pow(10, 6))),
      createFee: new BN(2 * LAMPORTS_PER_SOL),
    });

    const sig = await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [ix],
      payer: admin,
    });

    console.log(`Initialize config: ${sig}`);
  });

  // it("Updates the program config", async () => {
  //   const ix = await updateConfigIx(program, admin.publicKey, {
  //     param: 4,
  //     value: new BN(3 * LAMPORTS_PER_SOL),
  //   });

  //   const sig = await sendAndConfirmOptimalTransaction({
  //     connection,
  //     ixs: [ix],
  //     payer: admin,
  //   });

  //   console.log(`Update config: ${sig}`);
  // });

  it("Add new quote token", async () => {
    const ix = await addQuoteTokenIx(program, admin.publicKey, NATIVE_MINT);

    const sig = await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [ix],
      payer: admin,
    });

    console.log(`Add new quote token: ${sig}`);
  });

  // it("Update quote token", async () => {
  //   const ix = await updateQuoteTokenIx(program, admin.publicKey, NATIVE_MINT, {
  //     param: 0,
  //     value: new BN(90 * LAMPORTS_PER_SOL),
  //   });

  //   const sig = await sendAndConfirmOptimalTransaction({
  //     connection,
  //     ixs: [ix],
  //     payer: admin,
  //   });

  //   console.log(`Update quote token: ${sig}`);
  // });

  it("Create", async () => {
    const ix = await createIx(
      program,
      user.publicKey,
      NATIVE_MINT,
      mint.publicKey,
      {
        name: "Ansem Vs Tate",
        symbol: "BOX",
        uri: "https://cf-ipfs.com/ipfs/QmbUBYQ6vg3q2a4P93SGAkAbyn9p6aZ91V8Ly6UjM87rmW",
        supply: new BN(1 * Math.pow(10, 9)).mul(new BN(Math.pow(10, 6))),
        target: new BN(85 * LAMPORTS_PER_SOL),
        initVirtualQuoteReserves: new BN(30 * LAMPORTS_PER_SOL),
        initVirtualBaseReserves: new BN(1.073 * Math.pow(10, 9)).mul(
          new BN(Math.pow(10, 6))
        ),
        feeBps: new BN(200),
      }
    );

    const sig = await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [ix],
      payer: user,
      otherSigners: [mint],
    });

    console.log(`Create: ${sig}`);
  });

  it("Buy", async () => {
    const ix = await buyIx(
      program,
      user.publicKey,
      NATIVE_MINT,
      mint.publicKey,
      {
        quoteCost: new BN(1 * LAMPORTS_PER_SOL),
        minBaseAmount: new BN(0),
      }
    );

    const sig = await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [ix],
      payer: user,
    });

    console.log(`Buy: ${sig}`);
  });

  it("Sell", async () => {
    const ix = await sellIx(
      program,
      user.publicKey,
      NATIVE_MINT,
      mint.publicKey,
      {
        baseCost: new BN(32_449_596_774_194),
        minQuoteAmount: new BN(0),
      }
    );

    const sig = await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [ix],
      payer: user,
    });

    console.log(`Sell: ${sig}`);
  });

  it("Permit", async () => {
    const ix = await permitIx(
      program,
      user.publicKey,
      NATIVE_MINT,
      mint.publicKey
    );

    const sig = await sendTransactionWithoutConfirm({
      connection,
      ixs: [ix],
      payer: user,
    });

    console.log(`Permit: ${sig}`);
  });

  it("Withdraw", async () => {
    const buyInstruction = await buyIx(
      program,
      user.publicKey,
      NATIVE_MINT,
      mint.publicKey,
      {
        quoteCost: new BN(100 * LAMPORTS_PER_SOL),
        minBaseAmount: new BN(0),
      }
    );
    await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [buyInstruction],
      payer: user,
    });

    const ix = await withdrawIx(
      program,
      platform.publicKey,
      NATIVE_MINT,
      mint.publicKey
    );

    const sig = await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [ix],
      payer: platform,
    });

    console.log(`Withdraw: ${sig}`);
  });

  it("Create create fee", async () => {
    const ix = await collectCreateFeeIx(
      program,
      admin.publicKey,
      acceptor.publicKey,
      new BN(1 * LAMPORTS_PER_SOL)
    );

    const sig = await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [ix],
      payer: admin,
    });

    console.log(`Create fee: ${sig}`);
  });

  it("Collect trade fee", async () => {
    const ix = await collectTradeFeeIx(
      program,
      admin.publicKey,
      acceptor.publicKey,
      NATIVE_MINT,
      new BN(1 * LAMPORTS_PER_SOL)
    );

    const sig = await sendAndConfirmOptimalTransaction({
      connection,
      ixs: [ix],
      payer: admin,
      otherSigners: [acceptor],
    });

    console.log(`Collect trade fee: ${sig}`);
  });

  it("Deposit liquidity on raydium and burn lp token", async () => {
    const { ixs, lpMint } = await createLiquidityOnRaydiumIxs(
      raydiumCpSwapProgram,
      connection,
      platform.publicKey,
      NATIVE_MINT,
      mint.publicKey,
      new BN(79 * LAMPORTS_PER_SOL)
    );

    if (ixs.length == 1) {
      const sig = await sendAndConfirmOptimalTransaction({
        connection,
        ixs: ixs[0],
        payer: platform,
      });
      console.log(`Deposit liquidity on raydium: ${sig}`);
    } else {
      const marketSigs1 = await sendAndConfirmOptimalTransaction({
        connection,
        ixs: ixs[0],
        payer: platform,
      });
      const marketSigs2 = await sendAndConfirmOptimalTransaction({
        connection,
        ixs: ixs[1],
        payer: platform,
      });
      const sig = await sendAndConfirmOptimalTransaction({
        connection,
        ixs: ixs[2],
        payer: platform,
      });
      console.log(
        `Deposit liquidity on raydium: \n${marketSigs1} \n${marketSigs2} \n${sig}`
      );
    }

    const burnLpTokenIx = await burnAndCloseLpTokenIxs(
      connection,
      platform.publicKey,
      lpMint
    );
    const sig = await sendTransactionWithoutConfirm({
      connection,
      ixs: burnLpTokenIx,
      payer: platform,
    });
    console.log(`Burn lp token: ${sig}`);
  });
});
