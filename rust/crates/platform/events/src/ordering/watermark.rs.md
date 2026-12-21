# Ownership

This file owns the watermark boundary in Events ordering. Its planned source is listed in the [owning master](../../PLATFORM-EVENTS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact planned placement: [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 945; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Advance only the contiguous prefix of qualified processing or explicitly approved skips; max observed is not a watermark.

Reconciliation rule: A historical coverage watermark records the observed covered prefix and declared source revision separately from missing later events.

# Integration

```text
Durable event stream and partition proofs
   ↓
events/ordering/watermark
   ↓
Consumers, replay and checkpoint store
```

# Scalability

No semantic limit is imposed on scoped ordering records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for stream scope, partition ID, assignment generation, sequence, predecessor and contiguous watermark. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

Historical named case `EV89-03` (NotRun), exact verified owner master line 3664; [owner master](../../PLATFORM-EVENTS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read fictional stream S1 with supplied observed watermark position 3 and later position 5 present; preserve coverage through 3 and unresolved 4.

EV89-03 (NotRun), defined in the [owning master](../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.


## Former misplaced contract (reconciled owner scope; no new implementation)

<!-- Ordering / watermark; planned design only, no implementation claimed. -->

### Ownership

This file owns the watermark contract for Events `ordering`. The planned target `src/ordering/watermark.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 945.

### Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. No protected effect is executed here.

### Invariants

Bind accepted event append and required dispatch intent to a qualified persistence guarantee. Sequence is per promised partition/scope, not globally inferred from timestamps. Never treat broker relay success as authoritative record or reuse missing sequence numbers silently. Qualify authorized watermark at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. This is local history or status metadata only. Nothing here sends, routes, applies a downstream effect, or proves independent business acceptance.

### Integration

~~~text
approved scoped publish operation and storage owner
   ↓
Ordering / watermark
   ↓
durable event and dispatch coordination
~~~

### Scalability

No semantic limit is imposed on eligible watermark work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `DurabilityUnproven`, `SequenceGap`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `OperationId`, `EventId`, `Scope`, `Partition`, `Sequence`, `StoreCommit`, `OutboxRef`, `Cursor`, `Watermark`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

**Proposed; NotRun.** At src/ordering/watermark.rs, use an isolated fixture for this contract: Qualify authorized watermark at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
