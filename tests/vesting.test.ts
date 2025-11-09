import { beforeAll, describe, it } from "bun:test";
import * as anchor from "@coral-xyz/anchor";
import IDL from "../target/idl/vesting.json";
import type { Vesting } from "../target/types/vesting";
import { LiteSVM } from "litesvm";
import {
  address,
  generateKeyPair,
  generateKeyPairSigner,
  KeyPairSigner,
} from "@solana/kit";

describe("vesting", () => {
  let program: anchor.Program<Vesting>;

  let mint: KeyPairSigner;

  let employee: KeyPairSigner;
  let employer: KeyPairSigner;

  let vestingAccountPK: CryptoKey;
  let treasuryPK: KeyPairSigner;
  let employeePK: KeyPairSigner;
  let svm: LiteSVM;

  beforeAll(async () => {

    const wallets = await
      employer = await generateKeyPairSigner();
    employee = await generateKeyPairSigner();

    svm = new LiteSVM().withDefaultPrograms();
    svm.addProgramFromFile(address(IDL.address), "../target/deploy/vesting.so");

    svm.airdrop(employee.publicKey, BigInt(LAMPORTS_PER_SOL * 2.5));
    svm.airdrop(employer.publicKey, BigInt(LAMPORTS_PER_SOL * 2.5));
    program = new anchor.Program<Vesting>(
      IDL,
      program.provider,
    ) as anchor.Program<Vesting>;

    const mintKeypair = Keypair.generate();

    const lamptops = svm.minimumBalanceForRentExemption(BigInt(MINT_SIZE));
    const createMintTx = new Transaction()
      .add(
        SystemProgram.createAccount({
          fromPubkey: employer.publicKey,
          newAccountPubkey: mintKeypair.publicKey,
          lamports: Number(lamptops),
          space: MINT_SIZE,
          programId: TOKEN_PROGRAM_ID,
        }),
        createInitializeMintInstruction(
          mintKeypair.publicKey,
          2,
          employer.publicKey,
          null,
          TOKEN_PROGRAM_ID,
        ),
      )
      .sign(employer);

    svm.sendTransaction(createMintTx);
    const mint = mintKeypair.publicKey;

    [vestingAccountPK] = PublicKey.findProgramAddressSync(
      [Buffer.from("vesting_account"), Buffer.from("cock-and-balls")],
      program.programId,
    );
    [treasuryPK] = PublicKey.findProgramAddressSync(
      [Buffer.from("treasury"), Buffer.from("cock-and-balls")],
      program.programId,
    );
    [employeePK] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("employee_account"),
        employee.publicKey.toBuffer(),
        vestingAccountPK.toBuffer(),
      ],
      program.programId,
    );
  });

  it("create vesting account", async () => {
    const tx = await program.methods
      .createVestingAccount("cock-and-balls")
      .accounts({
        signer: employer.publicKey,
        mint,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .transaction();
    const { meta } = svm.simulateTransaction(tx);
    svm.sendTransaction(tx);
    const signature = meta().signature().toString();
    console.log("create vesting account tx ", signature);
    const va = await program.account.vestingAccount.fetch(vestingAccountPK);
  });
});

async function create_mint() { }
