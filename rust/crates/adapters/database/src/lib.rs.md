# lib.rs design contract

**Contract:** TRUST7-013 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose qualified backend capabilities and scoped operations only; helpers cannot bypass gates.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PersistenceProfileUnsupported does not fall back to mock. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-013-A1

Unqualified durable configuration starts no journal work. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Scoped page continuation under a verified snapshot

### Ownership

This file owns adapter-wide stable scoped record traversal contract.

### Does not own

This file does not own grant ownership, page-dependent business limits or deriving postings from reads.

### Invariants

Legacy adapter provides a scope plus after ID traversal. A qualified cursor binds actual scope, stable total order and source generation; tied timestamps use scoped record identity as tiebreaker. Revocation, filter change or expired generation invalidates cursor, not a silent restart. An end marker requires full coverage of the pinned range.

### Integration

~~~text
Authorized scoped query and pinned snapshot
   ↓
Scoped page continuation under a verified snapshot
   ↓
Database consumers and resumed exports
~~~

### Scalability

Return bounded pages and resumable owner position, with explicit incomplete coverage at budgets.

### Determinism

Frozen filter and order, physical/logical generation mapping, last emitted tuple and scope determine continuation.

### Resource safety

Recheck authority before exposing counts, IDs or content on each continuation.

### Errors

CursorGenerationExpired, QueryChanged, ScopeUnavailable.

### Serialization

Opaque versioned cursor, snapshot and scope identity, last order tuple and completeness status.

### Testing

**Proposed; NotRun.** Two Books share local ID and timestamp. Their independent cursors never join; equal timestamp within one authorized Book produces no omission across a page boundary.
