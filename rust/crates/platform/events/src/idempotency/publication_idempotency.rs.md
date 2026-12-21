<!-- Publication Idempotency; planned design only, no implementation claimed. -->

# Ownership

This file owns the publication idempotency contract for Events `idempotency`. The pinned owner design declares `src/idempotency/publication_idempotency.rs` at line 1234.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Qualify publication idempotency against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.

# Integration

~~~text
qualified subscription and scoped source stream
   ↓
Publication Idempotency
   ↓
consumer processing and durable checkpoint
~~~

# Scalability

No semantic limit is imposed on eligible publication idempotency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `HandlerUnconfirmed`, `CheckpointGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsumerId`, `SubscriptionRevision`, `Scope`, `EventId`, `Partition`, `ExpectedCheckpoint`, `OwnerEffectReceipt`, `AckStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Consumer commits effect for event 7 but loses ACK. Redelivery resolves exact receipt and advances qualified checkpoint once. Event 9 arriving before 8 cannot certify contiguous coverage through 9. At this module boundary, assert: Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Qualify publication idempotency against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.


## Candidate 124: canonical historical companion reconciliation (NotRun)

Publication evidence records preserve original event/operation identity and distinct attempt references, original producer scope and independent receipt kind; a repeated observation label does not create new publication or determine source effect. The [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1234) specifies the single canonical companion. Existing bytes remain intact; these are proposed inert evidence rules, not an operation or runtime migration.

**Proposed file-specific acceptance (NotRun).** P1/E1 has A1,A2 historical attempt references and no result, P2/E2 shares title. Preserve original IDs; no new publication or inferred effect.

### Archived historical semantics retained; proposed only

### Ownership

This file owns the publication idempotency boundary in Events idempotency. Its planned source is listed in the [owning master](../../PLATFORM-EVENTS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

### Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

### Invariants

Return previously committed same-content event; conflict on changed effect meaning under the same logical ID.

### Integration

```text
Scoped event/attempt identities and semantic digest
   ↓
events/idempotency/publication_idempotency
   ↓
Publication, delivery and consumer owners
```

### Scalability

No semantic limit is imposed on scoped idempotency records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

### Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

### Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

### Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

### Serialization

Use versioned typed fields for key kind, qualified scope, payload digest, record revision and expiry authority. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

### Testing

EV89-06 (NotRun), defined in the [owning master](../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
