# shared.rs design contract

**Contract:** TRUST6-020 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/shared.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Define backend-neutral scope and codec behavior producing exact typed records; keep unsupported required versions unqualified.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoredRecordVersionUnsupported cannot be silently normalized. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-020-A1

Equivalent malformed typed fixture fails in same semantic class across two qualified backends. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Keep shared purchase custody separate from membership admission

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3023366ff91ec887d2e3b67914599c8458152404`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Book-keyed storage; upstream service owns tenant/grant verification

**Typed input and preconditions:** BookScope, ActorId, current membership proof, revision and immutable supplier reference; pinned SharedRecords only filters Book and explicitly relies on caller gate..

**Required result:** Validate current actor and Book binding for protected reads/writes before shared path, and preserve writer identity as event fact not ownership substitution.

**Failure/no-effect boundary:** No support for untrusted Book selector or user-scope fallback. Same vendor ID across Books stays separate.

**Acceptance cases (NotRun):**

- B114-05-A: Eligible member reads scoped shared receipt under current grant.
- B114-05-B: Different Book with same vendor display reference cannot read or change original record.
