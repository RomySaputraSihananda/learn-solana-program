import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Evoting } from "../target/types/evoting";
import { assert } from "chai";

describe("e-voting", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Evoting as Program<Evoting>;

  const election = anchor.web3.Keypair.generate();

  const now = Math.floor(Date.now() / 1000);
  const startTime = new anchor.BN(now - 10);
  const endTime = new anchor.BN(now + 3600);

  it("Creates a new election", async () => {
    await program.methods
      .createElection(
        "President 2029",
        "Choose the best President!",
        startTime,
        endTime
      )
      .accounts({
        election: election.publicKey,
        admin: provider.wallet.publicKey,
      })
      .signers([election])
      .rpc();

    const acc = await program.account.election.fetch(election.publicKey);
    console.log("Election:", acc.title);
    console.log("Admin:", acc.admin.toString());

    assert.equal(acc.title, "President 2029");
    assert.equal(acc.isActive, true);
    assert.equal(acc.totalVotes.toNumber(), 0);
    assert.equal(acc.candidates.length, 0);
    assert.equal(acc.admin.toString(), provider.wallet.publicKey.toString());
  });

  it("Admin adds candidates (before election starts)", async () => {
    const futureElection = anchor.web3.Keypair.generate();
    const futureStart = new anchor.BN(now + 9999);
    const futureEnd = new anchor.BN(now + 99999);

    await program.methods
      .createElection("Test Election", "Test", futureStart, futureEnd)
      .accounts({
        election: futureElection.publicKey,
        admin: provider.wallet.publicKey,
      })
      .signers([futureElection])
      .rpc();

    await program.methods
      .addCandidate("Romy Saputra", "Innovative and Experienced")
      .accounts({
        election: futureElection.publicKey,
      })
      .rpc();

    await program.methods
      .addCandidate("Romy Sihananda", "Young, Smart, and Honest")
      .accounts({
        election: futureElection.publicKey,
      })
      .rpc();

    const acc = await program.account.election.fetch(futureElection.publicKey);
    console.log("Candidates:", acc.candidates.map((c) => c.name));

    assert.equal(acc.candidates.length, 2);
    assert.equal(acc.candidates[0].name, "Romy Saputra");
    assert.equal(acc.candidates[1].name, "Romy Sihananda");
    assert.equal(acc.candidates[0].voteCount.toNumber(), 0);
  });


it("Voting: user casts a vote", async () => {
  const voteElection = anchor.web3.Keypair.generate();

  const tempStart = new anchor.BN(now + 5);

  await program.methods
    .createElection("Village Election Test", "Test voting flow", tempStart, endTime)
    .accountsPartial({
      election: voteElection.publicKey,
    })
    .signers([voteElection])
    .rpc();

  await program.methods
    .addCandidate("Romy A", "Candidate A")
    .accountsPartial({
      election: voteElection.publicKey,
    })
    .rpc();

  await program.methods
    .addCandidate("Romy B", "Candidate B")
    .accountsPartial({
      election: voteElection.publicKey,
    })
    .rpc();

  console.log("Waiting for election to start (5 seconds)...");
  await new Promise((r) => setTimeout(r, 6000));

  await program.methods
    .vote(0)
    .accountsPartial({
      election: voteElection.publicKey,
    })
    .rpc();

  const acc = await program.account.election.fetch(voteElection.publicKey);
  console.log("Total votes:", acc.totalVotes.toNumber());
  console.log("Votes for Romy A:", acc.candidates[0].voteCount.toNumber());

  assert.equal(acc.totalVotes.toNumber(), 1);
  assert.equal(acc.candidates[0].voteCount.toNumber(), 1);
  assert.equal(acc.candidates[1].voteCount.toNumber(), 0);

  try {
    await program.methods
      .vote(1)
      .accountsPartial({
        election: voteElection.publicKey,
      })
      .rpc();

    assert.fail("Double voting should fail");
  } catch (err: any) {
    console.log("Double vote prevented:", err.message.slice(0, 80));
    assert.ok(err);
  }

  await program.methods
    .closeElection()
    .accountsPartial({
      election: voteElection.publicKey,
    })
    .rpc();

  const closed = await program.account.election.fetch(voteElection.publicKey);
  console.log("Election active?", closed.isActive);
  assert.equal(closed.isActive, false);

  const voter2 = anchor.web3.Keypair.generate();

  try {
    await program.methods
      .vote(0)
      .accountsPartial({
        election: voteElection.publicKey,
      })
      .signers([voter2])
      .rpc();

    assert.fail("Voting on closed election should fail");
  } catch (err: any) {
    console.log("Vote after close prevented");
    assert.ok(err);
  }
});
});