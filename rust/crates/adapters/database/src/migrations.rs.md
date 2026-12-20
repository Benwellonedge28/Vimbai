# migrations.rs design contract

**Contract:** TRUST6-013 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/migrations.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Stage authorized schema plan using exact revision/digest and mapping, verify legacy feature and receipt preservation before cutover.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MigrationPlanUnverified keeps old route authoritative. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-013-A1

Interrupt during stage, retry original plan and verify no partial activation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Schema compatibility fence

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `8f8d74f87026729f440757ccd42bdedab2cdf265`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Migration planner decides compatibility range; operator and durability owner authorize effect.

**Typed input and preconditions:** ObservedSchema, CandidateMaxSchema, ConfigMode, MigrationReceipt.

**Required result:** Keep mode semantics; explicit Verify deployment profile forbids automatic migration. Activate writers only after compatibility verified.

**Failure/no-effect boundary:** Newer-than-build is a hold, not acceptance based on schema name or rollback image.

**Acceptance cases (NotRun):**

- B101-17-A: Verify mode on older schema denies mutation.
- B101-17-B: Previous build cannot become writer for newer incompatible data.


## Batch 105 readiness rider: Distinguish fresh store from unreadable schema

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8f8d74f87026729f440757ccd42bdedab2cdf265`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Schema authority validates schema chain; tenant routing only activates compatible readers.

**Typed input and preconditions:** BackendId, observed schema version or Unknown, ExpectedStepDigestChain, FreshStoreProof, ExplicitMode and operation receipt..

**Required result:** Preserve legacy Apply default and newer-schema refusal. Protected migration requires explicit Apply with authorized scope and matching step digests; Verify cannot create or repair schema.

**Failure/no-effect boundary:** Unreadable version is not version 0 without independent fresh-store evidence. Missing metadata on occupied store is hold, never reinitialize or downgrade.

**Acceptance cases (NotRun):**

- B105-06-A: Unreadable version against occupied target prevents any new step or route.
- B105-06-B: Healthy version one below candidate expected: managed Verify refuses without altering schema or advancing version.


## Verify-only schema planning and cutover proofs

### Ownership

This file owns schema plan identity and verify-versus-apply decisions.

### Does not own

This file does not own altering business permissions or deciding accounting compatibility.

### Invariants

Legacy decide distinguishes UpToDate, Apply and WrittenByNewer. Qualified publication binds an explicit migration plan to expected predecessor and scope mapping, plus provider-specific exact value and relationship evidence; a version equality alone does not qualify changed mappings. Verify mode performs no mutations. Refuse a newer unsupported store without attempting backward repair.

### Integration

~~~text
Approved schema plan and source/target inventories
   ↓
Verify-only schema planning and cutover proofs
   ↓
Provider migration and activation gate
~~~

### Scalability

Track staged mapping chunks and keep the live route on the prior verified generation until verified promotion.

### Determinism

Key plan by original source/target revisions, ordered steps and exact mapping; changed plan requires renewed decision.

### Resource safety

Use checked DDL and reversible staging; avoid generic retry after unknown owner result.

### Errors

VerifyOnly, NewerSchemaUnsupported, MappingProofIncomplete.

### Serialization

Plan/version IDs, scope and source-map evidence, mode and admitted outcome.

### Testing

**Proposed; NotRun.** Schema reads current but absent, explicit null, zero and exact long decimals map incorrectly: fail activation; verify mode cannot write to fix it.
