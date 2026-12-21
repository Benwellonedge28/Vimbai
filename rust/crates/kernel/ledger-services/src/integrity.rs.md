# integrity.rs design contract

**Contract:** TRUST6-115 · **Owner lane:** Ledger Services · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/integrity.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve diagnostics, count/tolerance semantics and provenance separately from posting and chain authority.

## Boundary and compatibility

Services remains consumer-independent. It supplies scoped routing, diagnostic and orchestration services without replacing the Ledger Core rules or owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DiagnosticNotAuthoritative even if status pass. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-115-A1

Run unequal within-tolerance diagnostic next to exact validation refusal; no posting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Integrity as partial evidence

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `9dc421edf3b35635b1f1b3f1f19687354086fcb4`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger validation and authoritative completeness are separate observations.

**Typed input and preconditions:** LedgerCut, SequenceRange, LegDigests, CoveredPartitionSet, ReadGrant.

**Required result:** Qualify only complete authorized cut and exact source references. Verify the cryptographic and raw coverage proofs separately.

**Failure/no-effect boundary:** Missing partition or stale cut yields NotQualified; no silent partial total.

**Acceptance cases (NotRun):**

- B101-08-A: Complete fixture matches expected sequence and exact totals.
- B101-08-B: Prune one shard while retaining same rounded total, and refuse completeness.


## Batch 110 readiness rider: Compare coverage by identity and independently trusted digest

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9dc421edf3b35635b1f1b3f1f19687354086fcb4`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Services and owner manifest

**Typed input and preconditions:** BookScope, exact byte digest, authoritative expected manifest digest and observed ID inventory; pinned reports hash/completeness diagnostics..

**Required result:** Return verified missing and unexpected ID sets and scoped trusted comparison separately.

**Failure/no-effect boundary:** Matching caller-supplied hashes or counts cannot qualify a mismatched cut/scope.

**Acceptance cases (NotRun):**

- B110-15-A: Expected A,B and found A,C yields missing B and unexpected C.
- B110-15-B: Matching digest from another Book never qualifies current recovery.


## Ledger completeness compares exact source linkage

### Ownership

This file owns interpretation of expected versus observed qualified posting coverage.

### Does not own

This file does not own cryptographic proofs, authorization issuance or financial correction.

### Invariants

Legacy check_completeness compares provided counts. Qualified completeness checks the same Book and cut using exact expected/observed original identities and posting links; report mismatched, missing and extra separately. Equal counts and balanced aggregate do not prove full coverage. Preserve legacy count check explicitly as a statistic.

### Integration

~~~text
Scoped expected receipt manifest and durable observed identities
   ↓
Ledger completeness compares exact source linkage
   ↓
Reconciliation and report qualification
~~~

### Scalability

Compare large sets by bounded deterministic streams; exhausted/paused inputs leave incomplete evidence.

### Determinism

Pin predicate, scope and ledger cut before comparing; equality of totals is never a fallback.

### Resource safety

Restrict source refs to authorized callers; do not mutate entries to make a match.

### Errors

IdentityLinkMismatch, CoverageIncomplete, CutMismatch.

### Serialization

Manifest/cut IDs, expected/actual counts, missing/extra classes and exact qualified status.

### Testing

**Proposed; NotRun.** Two balanced books report the same row count, but one contains an unexpected entry instead of a required one. Qualified completeness fails.
