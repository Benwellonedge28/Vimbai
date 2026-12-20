# document_http.rs design contract

**Contract:** TRUST10-011 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/document_http.rs). Pinned source sampled (b9f7407a87f7fb423875890dd2beb02786834839). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Check authorized exact immutable revision independent of latest or public presence claims.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DocumentRevisionInaccessible yields no metadata fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-011-A1

Follow old approved revision after correction; foreign revision remains opaque. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Separate upload and scoped entity attachment proof

[Review scope](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b9f7407a87f7fb423875890dd2beb02786834839`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API documents qualification

**Typed input and preconditions:** Pinned fixture addresses filing, search and linking; synthetic BookScope, expected file receipt and eligible entity..

**Required result:** Keep route behavior. Qualify linked state only from independently observed owner relation and exact artifact revision.

**Failure/no-effect boundary:** An upload response alone never proves entity attachment or accounting.

**Acceptance cases (NotRun):**

- B112-11-A: Qualified B1 file links exactly once to B1 entity with receipt.
- B112-11-B: Valid ingested media with no eligible entity remains deliberately unlinked.


## Document evidence regression fixture

### Ownership

This file owns isolated document outcome verification and compatibility. Retain the existing compatibility behavior at pinned source line 85.

### Does not own

This file does not own production owner behavior, external actions, rollout readiness or authorization.

### Invariants

Query filter and resulting counts must hold a stable edition; result errors do not imply an empty register.

### Integration

~~~text
Pinned synthetic local owner and exact requested fixture scope
   ↓
Document evidence regression fixture
   ↓
Independent UI or endpoint regression evidence
~~~

### Scalability

Bound fixtures and preserve distinct evidence across configured batch sizes; no business semantic cardinality limit.

### Determinism

Freeze synthetic owner, exact input order, identity and checkpoint.

### Resource safety

Use local fixture-only substitutes and release handles; never write production or contact external destinations.

### Errors

Keep missing, rejected, partial, externally unobserved and successful states distinct.

### Serialization

Record exact typed inputs, declared basis, compatibility and expected versus observed results.

### Testing

**Proposed; NotRun.** Query tag A from stable two-item fixture; expected one exact match and unchanged overall count two, continuation error explicit.
