import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { makeKeypairs, airdropIfRequired } from "@solana-developers/helpers";
import { randomBytes } from "node:crypto";
import { ScApp } from "../target/types/sc_app";
import { PublicKey, Keypair } from "@solana/web3.js";
import { assert } from "chai";

const SCA_ACCOUNT = "sca_account";
const SCA_USER_ACCOUNT = "sca_user_account";
const PRODUCT_ACCOUNT = "product_account";

describe("sc-app", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const provider = anchor.getProvider();
  const wallet = provider.wallet as unknown as Keypair;

  const testAccounts = makeKeypairs(3);
  const alice = testAccounts[0];
  const bob = testAccounts[1];
  const carol = testAccounts[2];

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

  describe("Approve product", () => {
    const [created_va] = PublicKey.findProgramAddressSync(
      [Buffer.from(SCA_ACCOUNT), carol.publicKey.toBuffer()],
      program.programId,
    );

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
});
