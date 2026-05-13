import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { makeKeypairs, airdropIfRequired } from "@solana-developers/helpers";
import { randomBytes } from "node:crypto";
import { ScApp } from "../target/types/sc_app";
import { PublicKey, Keypair } from "@solana/web3.js";
import { assert } from "chai";

const SCA_ACCOUNT = "sca_account";
const SCA_USER_ACCOUNT = "sca_user_account";
const SCA_VAULT_ACCOUNT = "sca_vault";
const PRODUCT_ACCOUNT = "product_account";
const CONTRACT_ACCOUNT = "contract_account";

describe("sc-app", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider();
  const wallet = provider.wallet as unknown as Keypair;

  const testAccounts = makeKeypairs(7);
  const alice = testAccounts[0];
  const bob = testAccounts[1];
  const carol = testAccounts[2];
  const dave = testAccounts[3];
  const eve = testAccounts[4];
  const fred = testAccounts[5];
  const greg = testAccounts[6];

  const program = anchor.workspace.scApp as Program<ScApp>;

  const [created_org] = PublicKey.findProgramAddressSync(
    [Buffer.from(SCA_ACCOUNT), wallet.publicKey.toBuffer()],
    program.programId,
  );
  it("Create Actor", async () => {
    const [created_user] = PublicKey.findProgramAddressSync(
      [
        Buffer.from(SCA_USER_ACCOUNT),
        wallet.publicKey.toBuffer(),
        created_org.toBuffer(),
      ],
      program.programId,
    );
    const tx = await program.methods
      .registerActor("organization 1", {
        organization: {},
      })
      .rpc();

    const created_actor = await program.account.scActor.fetch(created_org);
    const created_user_actor = await program.account.scaUser.fetch(
      created_user,
    );

    assert.equal(created_actor.name, "organization 1");
    assert.deepStrictEqual(created_actor.accountType, {
      organization: {},
    });
    assert.equal(
      created_actor.authority.toBase58(),
      wallet.publicKey.toBase58(),
    );

    assert.equal(
      created_actor.authority.toBase58(),
      created_user_actor.address.toBase58(),
    );
    assert.deepStrictEqual(created_user_actor.role, {
      admin: {},
    });
    assert.equal(
      created_user_actor.address.toBase58(),
      wallet.publicKey.toBase58(),
    );
  });

  describe("deposit and widthdraw from vault account", () => {
    const [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from(SCA_VAULT_ACCOUNT), created_org.toBuffer()],
      program.programId,
    );

    it("Deposit funds", async () => {
      const depositAmount = new anchor.BN(1_000_000_000);

      const initialBalance = await provider.connection.getBalance(vaultPda);

      const tx = await program.methods
        .depositToVault(depositAmount)
        .accounts({
          scActor: created_org,
        })
        .rpc();

      const finalBalance = await provider.connection.getBalance(vaultPda);

      assert.equal(
        finalBalance - initialBalance,
        depositAmount.toNumber(),
        "The vault balance should have increased by exactly the deposit amount.",
      );
    });

    it("Withdraw from Vault", async () => {
      const [vaultPda] = PublicKey.findProgramAddressSync(
        [Buffer.from(SCA_VAULT_ACCOUNT), created_org.toBuffer()],
        program.programId,
      );

      const withdrawAmount = new anchor.BN(10_000_000);
      const initialVaultBalance = await provider.connection.getBalance(
        vaultPda,
      );

      const tx = await program.methods
        .withdrawFromVault(withdrawAmount)
        .accounts({
          scActor: created_org,
        })
        .rpc();

      const finalVaultBalance = await provider.connection.getBalance(vaultPda);

      assert.equal(
        initialVaultBalance - finalVaultBalance,
        withdrawAmount.toNumber(),
        "Vault balance should decrease by the withdrawn amount",
      );
    });
  });

  describe("Register user", () => {
    before(async () => {
      for (const testAccount of testAccounts) {
        await airdropIfRequired(
          provider.connection,
          testAccount.publicKey,
          1000000000,
          1000000000,
        );
      }
    });

    const [created_user] = PublicKey.findProgramAddressSync(
      [
        Buffer.from(SCA_USER_ACCOUNT),
        alice.publicKey.toBuffer(),
        created_org.toBuffer(),
      ],
      program.programId,
    );

    it("Register user with organization", async () => {
      const tx = await program.methods
        .registerWithActor("user 1", alice.publicKey, {
          participant: {},
        })
        .accounts({
          scActor: created_org,
        })
        .rpc();

      const created_user_actor = await program.account.scaUser.fetch(
        created_user,
      );
      assert.equal(created_user_actor.name, "user 1");
      assert.equal(
        created_user_actor.address.toBase58(),
        alice.publicKey.toBase58(),
      );
      assert.deepStrictEqual(created_user_actor.role, {
        participant: {},
      });
    });

    it("Fail to register user with organization", async () => {
      try {
        const tx = await program.methods
          .registerWithActor("user 1", bob.publicKey, {
            admin: {},
          })
          .accounts({
            scActor: created_org,
            authority: alice.publicKey,
          })
          .signers([alice])
          .rpc();
      } catch (error) {
        const err = error as anchor.AnchorError;
        assert.strictEqual(err.error.errorCode.code, "InvalidPermission");
      }
    });
  });

  const productId = Array.from(randomBytes(16));
  const [created_product] = PublicKey.findProgramAddressSync(
    [
      Buffer.from(PRODUCT_ACCOUNT),
      created_org.toBuffer(),
      Buffer.from(productId),
    ],
    program.programId,
  );
  it("Create product", async () => {
    let asset = Keypair.generate();
    let collection = Keypair.generate();

    try {
      const tx = await program.methods
        .createProduct("product 1", productId, "https://example.com")
        .accounts({
          scActor: created_org,
          asset: asset.publicKey,
          collection: collection.publicKey,
        })
        .signers([asset, collection, wallet.payer])
        .rpc();

      const created_product_account = await program.account.product.fetch(
        created_product,
      );

      assert.equal(created_product_account.name, "product 1");
      assert.equal(
        created_product_account.authority.toBase58(),
        wallet.publicKey.toBase58(),
      );
      assert.equal(
        created_product_account.prductMetadata.toBase58(),
        asset.publicKey.toBase58(),
      );
    } catch (error) {
      assert.equal(error, null);
      console.log(error);
    }
  });

  const [created_va] = PublicKey.findProgramAddressSync(
    [Buffer.from(SCA_ACCOUNT), carol.publicKey.toBuffer()],
    program.programId,
  );
  describe("Approve product", () => {
    const [created_user] = PublicKey.findProgramAddressSync(
      [
        Buffer.from(SCA_USER_ACCOUNT),
        carol.publicKey.toBuffer(),
        created_va.toBuffer(),
      ],
      program.programId,
    );

    let asset = Keypair.generate();
    before(async () => {
      for (const testAccount of testAccounts) {
        await airdropIfRequired(
          provider.connection,
          testAccount.publicKey,
          1000000000,
          1000000000,
        );
      }

      const tx = await program.methods
        .registerActor("organization 2", {
          verificationAuthority: {},
        })
        .accounts({
          authority: carol.publicKey,
        })
        .signers([carol])
        .rpc();
    });

    it("Successfully registers the Verification Authority", async () => {
      const verifierActor = await program.account.scActor.fetch(created_va);

      assert.deepStrictEqual(verifierActor.accountType, {
        verificationAuthority: {},
      });
    });

    it("Register verification participant", async () => {
      const tx = await program.methods
        .registerWithActor("participant 1", bob.publicKey, {
          participant: {},
        })
        .accounts({
          scActor: created_va,
          authority: carol.publicKey,
        })
        .signers([carol])
        .rpc();
    });

    it("Fail to approve product", async () => {
      try {
        let product = await program.account.product.fetch(created_product);

        const tx = await program.methods
          .approveProduct("https://example.com")
          .accounts({
            asset: asset.publicKey,
            collection: product.collection,
            scActor: created_va,
            product: created_product,
            authority: bob.publicKey,
          })
          .signers([asset, bob])
          .rpc();

        product = await program.account.product.fetch(created_product);

        assert.equal(
          product.authorizationMetadata.toBase58(),
          asset.publicKey.toBase58(),
        );
        assert.deepStrictEqual(product.authoriationStatus, {
          authorized: {},
        });
        assert.notDeepEqual(product.authoriationStatus, {
          revoked: {},
        });
      } catch (error) {
        const err = error as anchor.AnchorError;
        assert.strictEqual(err.error.errorCode.code, "InvalidPermission");
      }
    });

    it("Approve product", async () => {
      let product = await program.account.product.fetch(created_product);
      let asset = Keypair.generate();
      const tx = await program.methods
        .approveProduct("https://example.com")
        .accounts({
          asset: asset.publicKey,
          collection: product.collection,
          scActor: created_va,
          product: created_product,
          authority: carol.publicKey,
        })
        .signers([asset, carol])
        .rpc();

      product = await program.account.product.fetch(created_product);

      assert.equal(
        product.authorizationMetadata.toBase58(),
        asset.publicKey.toBase58(),
      );
      assert.deepStrictEqual(product.authoriationStatus, {
        authorized: {},
      });
    });

    it("Revoke product approval", async () => {
      let product = await program.account.product.fetch(created_product);

      const tx = await program.methods
        .revokeProductApproval()
        .accounts({
          asset: product.authorizationMetadata,
          collection: product.collection,
          scActor: created_va,
          product: created_product,
          authority: carol.publicKey,
        })
        .signers([carol])
        .rpc();

      product = await program.account.product.fetch(created_product);

      assert.equal(
        product.authorizationMetadata.toBase58(),
        PublicKey.default.toBase58(),
      );
      assert.deepStrictEqual(product.authoriationStatus, {
        revoked: {},
      });
    });
  });

  describe("Transfer product", () => {
    const [created_logistics] = PublicKey.findProgramAddressSync(
      [Buffer.from(SCA_ACCOUNT), dave.publicKey.toBuffer()],
      program.programId,
    );

    const newProductId = Array.from(randomBytes(16));
    const [newProduct] = PublicKey.findProgramAddressSync(
      [
        Buffer.from(PRODUCT_ACCOUNT),
        created_org.toBuffer(),
        Buffer.from(newProductId),
      ],
      program.programId,
    );

    let contractPda: anchor.web3.PublicKey;
    let orgVaultPda: anchor.web3.PublicKey;
    let logisticsVaultPda: anchor.web3.PublicKey;
    let createdRetailerPda: anchor.web3.PublicKey;
    let retailerVaultPda: anchor.web3.PublicKey;

    const proposedAmount = new anchor.BN(1_000_000_000); // 1 SOL

    before(async () => {
      // 1. Derive necessary PDAs
      [contractPda] = PublicKey.findProgramAddressSync(
        [Buffer.from(CONTRACT_ACCOUNT), newProduct.toBuffer()],
        program.programId,
      );

      [orgVaultPda] = PublicKey.findProgramAddressSync(
        [Buffer.from(SCA_VAULT_ACCOUNT), created_org.toBuffer()],
        program.programId,
      );

      [logisticsVaultPda] = PublicKey.findProgramAddressSync(
        [Buffer.from(SCA_VAULT_ACCOUNT), created_logistics.toBuffer()],
        program.programId,
      );

      [createdRetailerPda] = PublicKey.findProgramAddressSync(
        [Buffer.from(SCA_ACCOUNT), eve.publicKey.toBuffer()],
        program.programId,
      );

      [retailerVaultPda] = PublicKey.findProgramAddressSync(
        [Buffer.from(SCA_VAULT_ACCOUNT), createdRetailerPda.toBuffer()],
        program.programId,
      );

      // 2. Setup: Fund the Organization's Vault so it can propose contracts
      await program.methods
        .depositToVault(proposedAmount)
        .accounts({
          scActor: created_org,
        })
        .rpc();

      //3. Setup: create product and approve
      let asset = Keypair.generate();
      let collection = Keypair.generate();

      //Create new product by originally created organization
      await program.methods
        .createProduct("product 2", newProductId, "https://example.com")
        .accounts({
          scActor: created_org,
          asset: asset.publicKey,
          collection: collection.publicKey,
        })
        .signers([asset, collection, wallet.payer])
        .rpc();

      //approve newly created product
      let approvedAsset = Keypair.generate();
      await program.methods
        .approveProduct("https://example.com")
        .accounts({
          asset: approvedAsset.publicKey,
          collection: collection.publicKey,
          scActor: created_va,
          product: newProduct,
          authority: carol.publicKey,
        })
        .signers([approvedAsset, carol])
        .rpc();

      // 4. Setup: Register Eve as a Retailer
      await program.methods
        .registerActor("retailer_store", { retailer: {} })
        .accounts({
          authority: eve.publicKey,
        })
        .signers([eve])
        .rpc();

      //4. Setup: Register logistics
      const tx = await program.methods
        .registerActor("logistics", {
          logistics: {},
        })
        .accounts({
          authority: dave.publicKey,
        })
        .signers([dave])
        .rpc();

      // const tx2 = await program.methods
      //   .registerWithActor("logistics", eve.publicKey, {
      //     admin: {},
      //   })
      //   .accounts({
      //     scActor: created_logistics,
      //     authority: dave.publicKey,
      //   })
      //   .signers([dave])
      //   .rpc();
    });

    it("Organization proposes a contract to Logistics", async () => {
      await program.methods
        .proposeContract(proposedAmount)
        .accounts({
          scActor: created_org,
          product: newProduct,
          logisticsActor: created_logistics,
        })
        .rpc();

      const contractData = await program.account.escrowContract.fetch(
        contractPda,
      );
      assert.deepEqual(contractData.status, { pending: {} });
      assert.equal(contractData.amount.toString(), proposedAmount.toString());
    });

    it("Logistics accepts the contract", async () => {
      await program.methods
        .acceptContract()
        .accounts({
          authority: dave.publicKey,
          logisticsActor: created_logistics,
          contract: contractPda,
        })
        .signers([dave])
        .rpc();

      const contractData = await program.account.escrowContract.fetch(
        contractPda,
      );
      assert.deepEqual(contractData.status, { accepted: {} });
    });

    it("Transfer Product: Organization -> Logistics", async () => {
      await program.methods
        .transferProduct()
        .accounts({
          authority: wallet.publicKey,
          product: newProduct,
          scActor: created_org,
          receiver: created_logistics,
          logisticsVault: logisticsVaultPda, // Required by struct, but not mutated in this path
          retailerWallet: wallet.publicKey, // Dummy wallet for this path
        })
        .rpc();

      const productData = await program.account.product.fetch(newProduct);

      // Verify state changed to InTransit and owner is Logistics
      assert.deepEqual(productData.state, { inTransit: {} });
      assert.equal(
        productData.owningActor.toBase58(),
        created_logistics.toBase58(),
      );
    });

    it("Transfer Custody Within Logistics Organization", async () => {
      // Let's say Dave (admin) hands it off to Fred (another logistics worker)
      // First, register Fred as a user under Logistics
      const [fredUser] = PublicKey.findProgramAddressSync(
        [
          Buffer.from(SCA_USER_ACCOUNT),
          fred.publicKey.toBuffer(),
          created_logistics.toBuffer(),
        ],
        program.programId,
      );

      await program.methods
        .registerWithActor("fred_driver", fred.publicKey, { participant: {} })
        .accounts({
          authority: dave.publicKey, // Dave is the admin registering Fred
          scActor: created_logistics,
        })
        .signers([dave])
        .rpc();

      // Dave transfers internal custody to Fred
      await program.methods
        .transferProductWithinOrganization(fred.publicKey)
        .accounts({
          authority: dave.publicKey,
          product: newProduct,
          scActor: created_logistics,
        })
        .signers([dave])
        .rpc();

      const productData = await program.account.product.fetch(newProduct);
      assert.equal(productData.custodian.toBase58(), fredUser.toBase58());
    });

    it("Transfer Product: Logistics -> Retailer (Delivers and Payouts)", async () => {
      const initialLogisticsVaultBalance = await provider.connection.getBalance(
        logisticsVaultPda,
      );

      // Dave (Logistics authority) delivers it to Eve (Retailer)
      await program.methods
        .transferProduct()
        .accounts({
          authority: dave.publicKey,
          product: newProduct,
          scActor: created_logistics,
          receiver: createdRetailerPda,
          logisticsVault: logisticsVaultPda, // Receives the proposedAmount
          retailerWallet: retailerVaultPda, // Receives the rent exemption from the closed contract
        })
        .signers([dave])
        .rpc();

      // 1. Verify Product State
      const productData = await program.account.product.fetch(newProduct);
      assert.deepEqual(productData.state, { delivered: {} });
      assert.equal(
        productData.owningActor.toBase58(),
        createdRetailerPda.toBase58(),
      );

      // 2. Verify Contract is Closed (fetching it should throw an error)
      try {
        await program.account.escrowContract.fetch(contractPda);
        assert.fail("Contract account should have been closed");
      } catch (e) {
        assert.include(e.message, "Account does not exist or has no data");
      }

      // 3. Verify Logistics Vault got Paid
      const finalLogisticsVaultBalance = await provider.connection.getBalance(
        logisticsVaultPda,
      );
      assert.equal(
        finalLogisticsVaultBalance - initialLogisticsVaultBalance,
        proposedAmount.toNumber(),
        "Logistics vault should have received the escrowed funds",
      );
    });
  });
});
