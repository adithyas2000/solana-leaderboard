import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { SolanaLeaderboard } from "../target/types/solana_leaderboard";
import { getFundsToWallet } from "./utils";
import { assert } from "chai";
const newUser = anchor.web3.Keypair.generate();
describe("solana-leaderboard", () => {
  // let newUser: anchor.web3.Keypair;
  // before(async () => {
  //   console.log("Generating new user...");
  //   newUser = anchor.web3.Keypair.generate();
  //   console.log("Funding new user...");
  //   await getFundsToWallet(anchor.getProvider().connection, newUser.publicKey, 5);
  //   console.log("New user funded!");
  // });
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.solanaLeaderboard as Program<SolanaLeaderboard>;

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.initialize().rpc();
    console.log("Your transaction signature", tx);
  });

  it("Creates a leaderboard!", async () => {

    console.log("Funding new user...");
    await getFundsToWallet(anchor.getProvider().connection, newUser.publicKey, 5);
    console.log("New user funded!");


    const [leaderboardPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("leaderboard"),
        newUser.publicKey.toBuffer(),
        Buffer.from("L1"),
      ],
      program.programId);
    const tx = await program.methods.createLeaderboard("L1").accounts({
      signer: newUser.publicKey,
    })
      .signers([newUser])
      .rpc();
    const leaderboardAccount = await program.account.leaderboard.fetch(leaderboardPda);
    assert.equal(leaderboardAccount.owners.length, 1);
    assert.equal(leaderboardAccount.owners[0].toString(), newUser.publicKey.toString());
    assert.isNotNull(leaderboardAccount.firstPage);

    const leaderboardFirstPageAccount = await program.account.leaderboardPage.fetch(leaderboardAccount.firstPage);
    assert.equal(leaderboardFirstPageAccount.leaderboard.toString(), leaderboardPda.toString());
    assert.equal(leaderboardFirstPageAccount.pageNumber.toString(), new BN(1).toString());
    assert.isNull(leaderboardFirstPageAccount.nextPage);
    assert.isNull(leaderboardFirstPageAccount.previousPage);
    assert.equal(leaderboardFirstPageAccount.leaders.length, 0);

    console.log("Your transaction signature", tx);
  });

  it("Adds a score to a leaderboard!", async () => {
    const player = anchor.web3.Keypair.generate();

    const [leaderboardPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("leaderboard"), newUser.publicKey.toBuffer(), Buffer.from("L1")],
      program.programId);
    const tx = await program.methods.addScore(new BN(100), newUser.publicKey, "L1").accounts({
      signer: newUser.publicKey,
    })
      .signers([newUser])
      .rpc();
    // const leaderboardAccount = await program.account.leaderboard.fetch(leaderboardPda);
    // const leaderboardFirstPageAccount = await program.account.leaderboardPage.fetch(leaderboardAccount.firstPage);
    // assert.equal(leaderboardFirstPageAccount.leaders.length, 1);
    // assert.equal(leaderboardFirstPageAccount.leaders[0].score.toString(), new BN(100).toString());
    // assert.equal(leaderboardFirstPageAccount.leaders[0].wallet.toString(), newUser.publicKey.toString());
    console.log("Your transaction signature", tx);
  });
});
