# idempotency.rs design contract

**Contract:** TRUST8-005 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/idempotency.rs). Pinned source sampled (7a85dadefc77ed46c11a18134c5a7d8917502468). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Bind tenant/Book, operation, canonical digest and identity to original durable outcome; resolve unknown responses separately.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RequestDigestConflict or OutcomeUnknown never allows fresh replay with changed inputs. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-005-A1

Drop original reply, retry exact same operation and observe one receipt/effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Derive write outcome from independent owner

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `7a85dadefc77ed46c11a18134c5a7d8917502468`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Transport guard claims request; business owner confirms effect

**Typed input and preconditions:** Scoped route fingerprint, Book/principal, operation ID, immutable payload and optional effect receipt; pinned opt-in guard can retain in-progress claim or replay response..

**Required result:** Classify exact replay, request conflict, in progress and committed separately; current restriction applies to receipt disclosure; effect proof only from owner.

**Failure/no-effect boundary:** A response claim or expiry cannot justify a substitute operation or infer receipt. Legacy opt-in does not make protected writes unguarded.

**Acceptance cases (NotRun):**

- B109-01-A: Response lost after durable effect: exact original receipt resolved from owner without duplicate.
- B109-01-B: Changed request with same key conflicts; owner effect history is untouched.


## HTTP retry status versus durable domain receipt

### Ownership

This file owns API request claim and safe scoped replay of its representation.

### Does not own

This file does not own committing a domain effect or undoing a valid commit on cancellation.

### Invariants

Legacy claim-before-work and stored response remain compatibility. Protected writes persist a canonical original owner intent binding before effect admission. A stale in-flight HTTP claim is not proof of failure or success: query original owner outcome and return committed receipt, authorized denial or unresolved. Never restart a protected write under a new ID after lost reply.

### Integration

~~~text
Scoped write and original authority receipt
   ↓
HTTP retry status versus durable domain receipt
   ↓
HTTP clients and verified retry responses
~~~

### Scalability

Bound retained replay representations without truncating a cached answer into authoritative result.

### Determinism

Bind route schema, scope, authenticated actor and semantically relevant request inputs to the original operation.

### Resource safety

Recheck read authority on replay and prevent private result leakage after revocation.

### Errors

IntentConflict, EffectUnresolved, ReplayScopeDenied.

### Serialization

Request/owner operation IDs, request class and safe outcome with typed receipt reference.

### Testing

**Proposed; NotRun.** A durable ledger commit loses reply and client cancels. Original retry returns one receipt after owner lookup; no undo and no second write.
