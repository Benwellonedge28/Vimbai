# Ownership

This file owns long-lived dedupe at owner commit.

Exact planned placement: [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1242; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 1242 of the pinned master; no implementation at this path.
Proposed qualified behavior: Use persistently guarded intent rather than a bounded realtime optimization window; retention must preserve intended replay semantics.


Revision 89: Use transactional uniqueness or original-key owner receipts, not cache presence, for correctness.
Reconciliation rule: An observed historical duplicate relation retains the original event identity and separates transport observation from independently supplied business-result reference.

# Integration

```text
authorized scoped connector or event evidence
   ↓
long-lived dedupe at owner commit
   ↓
qualified consumer or delivery boundary
```

# Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

# Determinism

Pin stable identity, effective policy, payload type, version and ordering.

# Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

# Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

# Testing

Historical case `ECX04` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1427; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional duplicate event observation referencing E1 and original result record R1; preserve E1 and R1 without counting two distinct events.

Proposed acceptance IDs ECX01, ECX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

EV89-06 (NotRun), defined in the [owning master](../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.


---

**Planned file contract; NotRun.** src/idempotency/durable_deduplication.rs is named in **rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md**, line 1242. No Rust implementation exists at the pinned path.


## Former misplaced contract (reconciled owner scope; no new implementation)

<!-- Durable Deduplication; planned design only, no implementation claimed. -->

### Ownership

This file owns the durable deduplication contract for Events `idempotency`. The pinned owner design declares `src/idempotency/durable_deduplication.rs` at line 1242.

### Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

### Invariants

Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Carry durable deduplication with the exact qualified idempotency record. Do not infer another scope, source revision or owner outcome.

### Integration

~~~text
qualified subscription and scoped source stream
   ↓
Durable Deduplication
   ↓
consumer processing and durable checkpoint
~~~

### Scalability

No semantic limit is imposed on eligible durable deduplication work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `StaleFence`, `HandlerUnconfirmed`, `CheckpointGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ConsumerId`, `SubscriptionRevision`, `Scope`, `EventId`, `Partition`, `ExpectedCheckpoint`, `OwnerEffectReceipt`, `AckStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** **NotRun.** Consumer commits effect for event 7 but loses ACK. Redelivery resolves exact receipt and advances qualified checkpoint once. Event 9 arriving before 8 cannot certify contiguous coverage through 9. At this module boundary, assert: Only a current fenced consumer may advance complete progress. Transport ACK, handler result and durable effect are separate evidence. Durable effects and their acknowledgement must reconcile by scoped consumer/event identity before retry. Carry durable deduplication with the exact qualified idempotency record. Do not infer another scope, source revision or owner outcome.
