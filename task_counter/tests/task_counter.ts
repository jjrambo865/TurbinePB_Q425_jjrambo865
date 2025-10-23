import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { TaskCounter } from "../target/types/task_counter";
import { assert } from "chai";

describe("task_counter", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.TaskCounter as Program<TaskCounter>;
  const taskAccount = anchor.web3.Keypair.generate();

  it("Initializes task account", async () => {
    await program.methods
      .initialize(provider.wallet.publicKey)
      .accounts({
        taskAccount: taskAccount.publicKey,
        signer: provider.wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([taskAccount])
      .rpc();

    const account = await program.account.taskAccount.fetch(
      taskAccount.publicKey
    );

    assert.ok(account.user.equals(provider.wallet.publicKey));
    assert.equal(account.totalTasks.toNumber(), 0);
    assert.equal(account.completedTasks.toNumber(), 0);
    assert.equal(account.pendingTasks.toNumber(), 0);
  });

  it("Adds a task", async () => {
    await program.methods
      .addTask()
      .accounts({
        taskAccount: taskAccount.publicKey,
        signer: provider.wallet.publicKey,
      })
      .rpc();

    const account = await program.account.taskAccount.fetch(
      taskAccount.publicKey
    );

    assert.equal(account.totalTasks.toNumber(), 1);
    assert.equal(account.completedTasks.toNumber(), 0);
    assert.equal(account.pendingTasks.toNumber(), 1);
  });

  it("Adds multiple tasks", async () => {
    await program.methods
      .addTask()
      .accounts({
        taskAccount: taskAccount.publicKey,
        signer: provider.wallet.publicKey,
      })
      .rpc();

    await program.methods
      .addTask()
      .accounts({
        taskAccount: taskAccount.publicKey,
        signer: provider.wallet.publicKey,
      })
      .rpc();

    const account = await program.account.taskAccount.fetch(
      taskAccount.publicKey
    );

    assert.equal(account.totalTasks.toNumber(), 3);
    assert.equal(account.completedTasks.toNumber(), 0);
    assert.equal(account.pendingTasks.toNumber(), 3);
  });

  it("Completes a task", async () => {
    await program.methods
      .completeTask()
      .accounts({
        taskAccount: taskAccount.publicKey,
        signer: provider.wallet.publicKey,
      })
      .rpc();

    const account = await program.account.taskAccount.fetch(
      taskAccount.publicKey
    );

    assert.equal(account.totalTasks.toNumber(), 3);
    assert.equal(account.completedTasks.toNumber(), 1);
    assert.equal(account.pendingTasks.toNumber(), 2);
  });

  it("Completes remaining tasks", async () => {
    await program.methods
      .completeTask()
      .accounts({
        taskAccount: taskAccount.publicKey,
        signer: provider.wallet.publicKey,
      })
      .rpc();

    await program.methods
      .completeTask()
      .accounts({
        taskAccount: taskAccount.publicKey,
        signer: provider.wallet.publicKey,
      })
      .rpc();

    const account = await program.account.taskAccount.fetch(
      taskAccount.publicKey
    );

    assert.equal(account.totalTasks.toNumber(), 3);
    assert.equal(account.completedTasks.toNumber(), 3);
    assert.equal(account.pendingTasks.toNumber(), 0);
  });

  it("Fails to complete task when none pending", async () => {
    try {
      await program.methods
        .completeTask()
        .accounts({
          taskAccount: taskAccount.publicKey,
          signer: provider.wallet.publicKey,
        })
        .rpc();
      assert.fail("Should have thrown error");
    } catch (err) {
      assert.include(err.toString(), "NoPendingTasks");
    }
  });

  it("Resets counter", async () => {
    await program.methods
      .resetCounter()
      .accounts({
        taskAccount: taskAccount.publicKey,
        signer: provider.wallet.publicKey,
      })
      .rpc();

    const account = await program.account.taskAccount.fetch(
      taskAccount.publicKey
    );

    assert.equal(account.totalTasks.toNumber(), 0);
    assert.equal(account.completedTasks.toNumber(), 0);
    assert.equal(account.pendingTasks.toNumber(), 0);
  });
});