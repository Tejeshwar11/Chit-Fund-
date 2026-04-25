// app/src/hooks/useChitFund.ts
import { useCallback, useState } from "react";
import { useConnection, useWallet } from "@solana/wallet-adapter-react";
import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import {
  PublicKey,
  SystemProgram,
  LAMPORTS_PER_SOL,
  Transaction,
} from "@solana/web3.js";
import { PROGRAM_ID, SEEDS, TREASURY_WALLET } from "../utils/constants";
import { CreatePoolForm, ChitPool, MemberRecord, Round } from "../types";

export function useChitFund() {
  const { connection } = useConnection();
  const wallet = useWallet();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const getProvider = useCallback(() => {
    if (!wallet.publicKey || !wallet.signTransaction) {
      throw new Error("Wallet not connected");
    }
    return new anchor.AnchorProvider(
      connection,
      wallet as anchor.Wallet,
      { commitment: "confirmed" }
    );
  }, [connection, wallet]);

  const getProgram = useCallback(async () => {
    const provider = getProvider();
    // In production, import the IDL from the generated file
    const idl = await import("../../../target/idl/chitfund.json");
    return new Program(idl as any, PROGRAM_ID, provider);
  }, [getProvider]);

  // ── Derive PDAs ────────────────────────────────────────────────────────────
  const getPoolPda = (organizer: PublicKey, name: string): PublicKey => {
    const [pda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from(SEEDS.CHIT_POOL),
        organizer.toBuffer(),
        Buffer.from(name),
      ],
      PROGRAM_ID
    );
    return pda;
  };

  const getEscrowPda = (pool: PublicKey): PublicKey => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from(SEEDS.ESCROW), pool.toBuffer()],
      PROGRAM_ID
    );
    return pda;
  };

  const getMemberPda = (pool: PublicKey, member: PublicKey): PublicKey => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from(SEEDS.MEMBER), pool.toBuffer(), member.toBuffer()],
      PROGRAM_ID
    );
    return pda;
  };

  const getRoundPda = (pool: PublicKey, roundIndex: number): PublicKey => {
    const [pda] = PublicKey.findProgramAddressSync(
      [Buffer.from(SEEDS.ROUND), pool.toBuffer(), Buffer.from([roundIndex])],
      PROGRAM_ID
    );
    return pda;
  };

  // ── Create Pool ────────────────────────────────────────────────────────────
  const createPool = useCallback(
    async (form: CreatePoolForm) => {
      if (!wallet.publicKey) throw new Error("Wallet not connected");
      setLoading(true);
      setError(null);
      try {
        const program = await getProgram();
        const organizer = wallet.publicKey;
        const poolPda = getPoolPda(organizer, form.name);
        const escrowPda = getEscrowPda(poolPda);
        const organizerMemberPda = getMemberPda(poolPda, organizer);

        const contributionLamports = new BN(
          form.contributionAmountSol * LAMPORTS_PER_SOL
        );
        const roundDurationSeconds = new BN(
          form.roundDurationDays * 24 * 60 * 60
        );

        const tx = await program.methods
          .initializePool({
            name: form.name,
            contributionAmount: contributionLamports,
            maxMembers: form.maxMembers,
            roundDuration: roundDurationSeconds,
            collateralMultiplier: form.collateralMultiplier,
            currency: form.currency === "sol" ? { sol: {} } : { usdc: {} },
            protocolFeeBps: 200,
          })
          .accounts({
            organizer,
            pool: poolPda,
            escrow: escrowPda,
            organizerMember: organizerMemberPda,
            systemProgram: SystemProgram.programId,
          })
          .rpc();

        return { txId: tx, poolPda };
      } catch (e: any) {
        setError(e.message);
        throw e;
      } finally {
        setLoading(false);
      }
    },
    [wallet.publicKey, getProgram]
  );

  // ── Join Pool ──────────────────────────────────────────────────────────────
  const joinPool = useCallback(
    async (poolPda: PublicKey) => {
      if (!wallet.publicKey) throw new Error("Wallet not connected");
      setLoading(true);
      setError(null);
      try {
        const program = await getProgram();
        const escrowPda = getEscrowPda(poolPda);
        const memberPda = getMemberPda(poolPda, wallet.publicKey);

        const tx = await program.methods
          .joinPool()
          .accounts({
            memberWallet: wallet.publicKey,
            pool: poolPda,
            memberRecord: memberPda,
            escrow: escrowPda,
            systemProgram: SystemProgram.programId,
          })
          .rpc();

        return { txId: tx, memberPda };
      } catch (e: any) {
        setError(e.message);
        throw e;
      } finally {
        setLoading(false);
      }
    },
    [wallet.publicKey, getProgram]
  );

  // ── Contribute ─────────────────────────────────────────────────────────────
  const contribute = useCallback(
    async (poolPda: PublicKey, currentRound: number) => {
      if (!wallet.publicKey) throw new Error("Wallet not connected");
      setLoading(true);
      setError(null);
      try {
        const program = await getProgram();
        const escrowPda = getEscrowPda(poolPda);
        const memberPda = getMemberPda(poolPda, wallet.publicKey);
        const roundPda = getRoundPda(poolPda, currentRound);

        const tx = await program.methods
          .contribute()
          .accounts({
            memberWallet: wallet.publicKey,
            pool: poolPda,
            memberRecord: memberPda,
            currentRound: roundPda,
            escrow: escrowPda,
            systemProgram: SystemProgram.programId,
          })
          .rpc();

        return { txId: tx };
      } catch (e: any) {
        setError(e.message);
        throw e;
      } finally {
        setLoading(false);
      }
    },
    [wallet.publicKey, getProgram]
  );

  // ── Fetch All Pools ────────────────────────────────────────────────────────
  const fetchAllPools = useCallback(async (): Promise<ChitPool[]> => {
    try {
      const program = await getProgram();
      const pools = await (program.account as any).chitPool.all();
      return pools.map((p: any) => ({ publicKey: p.publicKey, ...p.account }));
    } catch (e: any) {
      console.error("Failed to fetch pools:", e);
      return [];
    }
  }, [getProgram]);

  return {
    loading,
    error,
    createPool,
    joinPool,
    contribute,
    fetchAllPools,
    getPoolPda,
    getMemberPda,
    getRoundPda,
  };
}
