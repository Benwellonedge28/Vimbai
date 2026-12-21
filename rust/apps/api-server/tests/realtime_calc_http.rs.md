# realtime_calc_http.rs design contract

**Contract:** TRUST11-024 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/realtime_calc_http.rs). Pinned source sampled (f477a7b0320e822758ea18c00c2e1138ab8e4970). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Verify exact bounded calculations on pinned authorized inputs with no posting.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RealtimeCalculationUnqualified doesn't approximate or use stale inputs. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-024-A1

Repeated exact inputs yield equal result; cancel before delivery causes no writes. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Separate mathematical HTTP regression from scheduler evidence

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f477a7b0320e822758ea18c00c2e1138ab8e4970`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API calculator qualification suite

**Typed input and preconditions:** Pinned tests exercise four calculators; exact candidate, scoped synthetic scenario and actual effect audit fixture..

**Required result:** Keep known wire/math regression and assert pure calculation has no durable scheduling or ledger side effect.

**Failure/no-effect boundary:** Passing synchronous helper does not mean report occurrence, bus delivery or financial post ran.

**Acceptance cases (NotRun):**

- B111-10-A: NPV fixture returns expected result and no scheduled task.
- B111-10-B: Synchronous error does not enqueue a background retry implicitly.


## Realtime Calc evidence regression fixture

### Ownership

This file owns isolated realtime calc outcome verification and compatibility. Retain the existing compatibility behavior at pinned source line 36.

### Does not own

This file does not own production owner behavior, external actions, rollout readiness or authorization.

### Invariants

Keep calculator owner identity, exact input basis and computed result despite API mediation.

### Integration

~~~text
Pinned synthetic local owner and exact requested fixture scope
   ↓
Realtime Calc evidence regression fixture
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

**Proposed; NotRun.** Four model responses carry separate source revisions; a missing owner output remains unavailable, never a fallback computed in the API.
