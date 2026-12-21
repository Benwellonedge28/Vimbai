# choose.rs design contract

**Contract:** TRUST6-004 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/choose.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Select explicit qualified backend and capabilities before mutation; mock/test profile cannot become production persistence.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DatabaseBackendUnavailable prevents fallback to a different store. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-004-A1

Requested PostgreSQL unavailable: fake and file receive zero mutation requests. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Resolve deployment backend explicitly after recovery

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3e5ff34cdc6a5c329a6e2927a19e69ee851732a7`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Engine/worker provider selection

**Typed input and preconditions:** Backend selector, authenticated database identity, expected schema and verified cut; pinned deployment requires configured Postgres without fallback..

**Required result:** Require exact authorized provider scope and active routing generation before traffic; before activation use isolated qualified rehearsal only.

**Failure/no-effect boundary:** Missing deployment DB never silently uses file or Neo4j and cannot reintroduce old state.

**Acceptance cases (NotRun):**

- B110-05-A: Missing configured Postgres blocks startup without alternate records.
- B110-05-B: Connected database at wrong cut/schema never qualifies even if conventional health endpoint answers.


## Hosted store selection and qualified readiness

### Ownership

This file owns explicit hosted provider selection and readiness classification.

### Does not own

This file does not own credentials, policy approval, or manufacturing a financial receipt.

### Invariants

The legacy selection names PostgreSQL when its variable is present and refuses Neo4j fallback. Keep configured, reachable, store identity verified and schema/write ready separate. Qualified startup verifies the intended store identity and schema before claiming Ready and never creates an empty substitute for an unavailable target.

### Integration

~~~text
Deployment configuration and expected store identity
   ↓
Hosted store selection and qualified readiness
   ↓
Runtime readiness and admission gates
~~~

### Scalability

Check readiness per deployment/store generation, not per mere configuration read.

### Determinism

Pin resolved deployment profile, registry revision and expected target identity before health evaluation.

### Resource safety

Reject missing or mismatching store selection; sanitize sensitive connection diagnostics.

### Errors

ProviderUnconfigured, StoreIdentityMismatch, SchemaUnready.

### Serialization

Profile and provider kind, expected target identity, schema generation and redacted result.

### Testing

**Proposed; NotRun.** Only a legacy Neo4j setting leaves hosted startup blocked; name-only Postgres or reachable wrong-store endpoint is not Ready.
