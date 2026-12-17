# move.rs design contract

**Contract:** TRUST9-030 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/store-move/tests/move.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Compare exact typed inventory, manifest and owner disposition independently of counts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoreMoveParityIncomplete keeps target private. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-030-A1

Replace one record with another to preserve count; verification catches changed semantic identity. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Detect truncation hidden by symmetric read limits

[Review scope](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `93749c1b06ca80080dc9e3cddea3f9ae0d6e1283`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Migration qualification owns readback fixture; both adapters expose coverage.

**Typed input and preconditions:** ResourcePolicy, chunk cursor, expected distinct records per kind, completed source and target coverage proofs..

**Required result:** Use stable strict cursor and fetch until end token; retain known source ordering and exact counts/checksums. Verify entire chosen scope before marking copy complete.

**Failure/no-effect boundary:** Equal visible subsets under equal caps are incomplete; restart same checkpoint only after matching digest and scope. Preserve file-to-file compatibility coverage.

**Acceptance cases (NotRun):**

- B105-04-A: Source contains three accounts and per-page budget two: qualified copy reads two pages and must include all three.
- B105-04-B: Target readback only exposes first two: reject parity even if first two byte digests match.
