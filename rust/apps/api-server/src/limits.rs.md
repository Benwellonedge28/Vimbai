# limits.rs design contract

**Contract:** TRUST9-002 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/limits.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Distinguish absent optional config from invalid explicit production config and retain a separately labelled legacy mode; bound request queue plus execution under named profile.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ExplicitResourceConfigInvalid blocks strict readiness. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-002-A1

Unparseable limit with a held queue causes no qualified dispatch; possible owner effect still resolves originally. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Retain bounded admission and classify expiry by phase

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0c41e80dc959e0068eb6b5d0aeb9012faf2ac495`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Runtime governs capacity; business owner resolves mutation effects

**Typed input and preconditions:** Capacity/queue/rate revision, deadline and context; pinned limits bound work and request starts..

**Required result:** Separate refused-before-start from running-timeout and owner-confirmed. Issue typed retry disposition without claiming effect rollback.

**Failure/no-effect boundary:** A running mutation timeout is not proof no effect; do not encourage replacement key. No per-consumer bespoke hardcoded accounting limit.

**Acceptance cases (NotRun):**

- B109-03-A: Synthetic full queue refuses with no business start.
- B109-03-B: Mutation times out after start; client resolves original effect identity and performs no duplicate.


## API admission deadlines and per-operation interruption outcomes

### Ownership

This file owns request resource admission and accurate interruption reporting.

### Does not own

This file does not own owner effect rollback or replacing per-item business outcomes with transport status.

### Invariants

Legacy middleware caps in-flight work and deadlines. A qualified administrative batch exposes each admitted item's independent result: no admission, durable applied, terminal denied or unknown after possible submit. Timeout must not be presented as reversal or blanket success. Resume only unresolved items through original owner inquiry.

### Integration

~~~text
Scoped administrative work and durable operation states
   ↓
API admission deadlines and per-operation interruption outcomes
   ↓
API clients and reconciliation views
~~~

### Scalability

Use bounded admission queues and per-scope fair budgets; release claim at cancellation without changing owner state.

### Determinism

Track original batch and item operation IDs plus order and decided cutoff.

### Resource safety

Prevent an abandoned client from causing repeated effects and protect denied item content.

### Errors

AdmissionRefused, DeadlineExceededBeforeSubmit, EffectUnknown.

### Serialization

Batch and item IDs, typed admission/effect states, safe reason and receipt references.

### Testing

**Proposed; NotRun.** Three requests give one applied, one denied and one response lost. Preserve all three statuses and look up only the unresolved result; do not automatically reapply.
