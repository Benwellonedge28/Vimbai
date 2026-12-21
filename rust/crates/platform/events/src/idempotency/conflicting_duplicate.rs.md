<!-- Publication ID reuse conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying reuse of one scoped event ID against its prior stored publication.

# Does not own

This file does not own payload schema ownership or consumer processing.

# Invariants

Identical replay resolves original receipt; changed canonical payload under the same identity conflicts and is not relayed.

# Integration

~~~text
Publication admission and durable lookup
   ↓
Publication ID reuse conflict
   ↓
Publisher status
~~~

# Scalability

Index by scoped ID and bound reads.

# Determinism

Compare using stored encoding revision.

# Resource safety

Never retrieve another scope's data.

# Errors

Conflict and LookupUnavailable are not acceptance.

# Serialization

Carry scope, original event ID and evidence reference.

# Testing

**Proposed; NotRun.** Replay identical then changed payload; there is one durable event and no extra relay.


## Former misplaced contract (reconciled owner scope; no new implementation)

<!-- Conflicting Duplicate; planned design only, no implementation claimed. -->

### Ownership

This file owns the conflicting duplicate contract for Events `idempotency`. The pinned owner design declares `src/idempotency/conflicting_duplicate.rs` at line 1239.

### Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

### Invariants

Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. For conflicting duplicate, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history.

### Integration

~~~text
qualified subscription and scoped source stream
   ↓
Conflicting Duplicate
   ↓
consumer processing and durable checkpoint
~~~

### Scalability

No semantic limit is imposed on eligible conflicting duplicate work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `StaleFence`, `HandlerUnconfirmed`, `CheckpointGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ConsumerId`, `SubscriptionRevision`, `Scope`, `EventId`, `Partition`, `ExpectedCheckpoint`, `OwnerEffectReceipt`, `AckStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** **NotRun.** Consumer commits effect for event 7 but loses ACK. Redelivery resolves exact receipt and advances qualified checkpoint once. Event 9 arriving before 8 cannot certify contiguous coverage through 9. At this module boundary, assert: Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. For conflicting duplicate, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history.
