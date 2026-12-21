# postgres.rs design contract

**Contract:** TRUST6-015 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/postgres.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind scope, configured isolation, operation identity and transactional effect receipt.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DatabaseCommitUnknown must resolve original operation, not infer rollback from timeout. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-015-A1

Terminate connection after possible commit and query original result; no second effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Distinguish qualified database durability from replica or full-service claims

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f6889961ae362d18ca6669df8e1becf51a028f6b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Postgres store implements transactions and Book scope

**Typed input and preconditions:** Dataset cut, database identity, provider/schema revision and observed deployment prerequisites; pinned implementation has transactional ledger records and Book-scoped locks..

**Required result:** Qualify Postgres effect and snapshot with independent exact semantic reads; derive cross-Book isolation in fixtures while holding original scope.

**Failure/no-effect boundary:** A valid transaction does not prove replication or full estate recovery; no inference across providers.

**Acceptance cases (NotRun):**

- B110-03-A: Concurrent synthetic writes in two Books preserve each expected sequence independently.
- B110-03-B: Ledger rows verified but one required non-ledger state unavailable: full-service recovery remains uncertified.


## Postgres active leases versus idle retention

### Ownership

This file owns pool admission, epoch-bound client reuse and retirement.

### Does not own

This file does not own financial permissions or atomicity proof from a healthy socket.

### Invariants

Legacy connect sets capacity and with manages reusable clients. A qualified pool counts in-flight acquisition plus active leases separately from idle retained clients. On generation rotation do not serve new requests with old leases; reject or drain across explicit policy. Discard clients with unresolved transaction state instead of placing them in idle pool.

### Integration

~~~text
Provider generation and scoped lease requests
   ↓
Postgres active leases versus idle retention
   ↓
Storage operations and resource monitoring
~~~

### Scalability

Use independent active and idle capacities, bounded waits and exact release accounting; a quota is not a semantic record limit.

### Determinism

Pin leases to store/epoch and original operation; cleanup releases exactly once regardless of cancellation order.

### Resource safety

Sanitize provider errors and keep tainted clients out of the reusable set.

### Errors

PoolBusy, StalePoolEpoch, ClientStateUnknown.

### Serialization

Generation and lease IDs, active/idle counts, acquisition disposition and safe error taxonomy.

### Testing

**Proposed; NotRun.** With two active slots and one idle quota, third request cannot open a client until an active slot releases; epoch rotation prevents reuse of an older idle client.
