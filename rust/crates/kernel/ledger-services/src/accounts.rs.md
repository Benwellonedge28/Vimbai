# accounts.rs design contract

**Contract:** TRUST6-112 · **Owner lane:** Ledger Services · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/accounts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve Book-scoped purpose mapping; preserve explicit bounded legacy fallback for Books predating roles, not another chart authority.

## Boundary and compatibility

Services remains consumer-independent. It supplies scoped routing, diagnostic and orchestration services without replacing the Ledger Core rules or owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountPurposeAmbiguous cannot route posting. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-112-A1

Renaming assigned account preserves selection while foreign duplicate never resolves. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Keep original canonical account identity

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0c1095bf4a6a1afec5b743d2c035939508cac752`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Services chart owner

**Typed input and preconditions:** BookScope, original/restored account IDs, chart revision, expected kind and purpose; pinned routes have legacy lookup and fallback..

**Required result:** Verify original ID and compatible stable mapping before comparing legs; explicitly record valid renames.

**Failure/no-effect boundary:** No display-name or role fallback when proving historic replay.

**Acceptance cases (NotRun):**

- B110-19-A: Same name in different Book cannot satisfy recovery mapping.
- B110-19-B: Changed title and same stable ID remains eligible if kind/purpose match.
