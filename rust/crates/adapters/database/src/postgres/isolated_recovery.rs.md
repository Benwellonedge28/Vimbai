# isolated_recovery.rs design contract

**Contract:** TRUST6-016 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/postgres/isolated_recovery.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Restore manifest and exact scope to non-serving staging generation; separately authorize promotion.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecoveryRootUnqualified cannot replace active target. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-016-A1

Interrupt replay and confirm live root untouched until verified switch. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Verify private schema and exact readback before commit

[Review scope](../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e2af5582b6bdb7a523b52dc60c6c53987647d02f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Isolated database publisher, not traffic authority

**Typed input and preconditions:** Archived cut, new private schema reference, version chain, expected ledger-only records and edges; pinned checks fsync, private schema and synchronous commit..

**Required result:** Commit only newly isolated schema after verified exact rows, scope and callback evidence. After loss of acknowledgment, resolve same publication operation independently.

**Failure/no-effect boundary:** No overwrite, active pointer switch, or claim beyond ledger-only result; conflicting destination or failed verification leaves no committed publication.

**Acceptance cases (NotRun):**

- B110-01-A: Existing schema gives conflict; preexisting contents stay unchanged.
- B110-01-B: Readback fails before transaction commit; no new schema receipt or change to active DB.


## Transactional publication to a fresh recovery schema

### Ownership

This file owns the isolated PostgreSQL publication boundary and its verified receipt.

### Does not own

This file does not own active route changes, ordinary writer activation or archive acceptance.

### Invariants

The existing transaction places schema, ledger rows, edges and verified receipt in one transaction. Keep existing-schema refusal and do not expose an intermediate row-only copy as published.

### Integration

~~~text
Validated recovery dump
   ↓
Transactional publication to a fresh recovery schema
   ↓
Isolated recovery receipt reader
~~~

### Scalability

Keep the prior active schema independent of staging size; refuse publication when bounded staging cannot preserve atomicity.

### Determinism

The expected record and directed-edge identities plus destination schema determine readback, not insertion order.

### Resource safety

Release failed staging via transaction rollback; resolve ambiguous commit by inspection of the same destination and receipt.

### Errors

Distinguish invalid record kind, destination already present, unavailable verification, and commit unconfirmed.

### Serialization

Preserve source record IDs, exact properties and directed edge triples; store only verified recovery evidence as receipt JSON.

### Testing

Proposed; NotRun. Interrupt after rows are staged and before the first edge. An independent connection must see neither the isolated receipt nor an active route change; after retry compare directed edge IDs and require a single verified receipt.

Provenance: pinned owner source, line 61; original design case `rust/crates/adapters/database/DATABASE-CUTOVER-ACCEPTANCE-107.md#DB107-10`.
