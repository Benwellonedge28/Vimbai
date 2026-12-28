# Execution model

**Contract:** TRUST4-RT-04 · **Owner lane:** Runtime · **Status:** Proposed; runtime verification NotRun.

**Source:** [47. Documentation architecture, line 2023](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/runtime/RUNTIME-DESIGN.md#L2023). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Admit job scope, budget and handler edition; persist dispatch identity before invoking, then classify NoEffect, Committed or Unknown based on owning outcome.

## Authority and compatibility

Runtime owns coordination and resource accounting only; it never grants domain authority or creates a posting. This path is a design proposal for the pinned layout.

Use safe Rust for future implementation. Preserve task identity, scoped leases and classified outcomes through compatible changes.

## Failure and recovery contract

ExecutionOutcomeUnknown is not success or unconditional retry.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-RT-04-A1)

Lose effect reply after commit; original operation is resolved and repeated delivery yields one effect.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Interrupted dispatch distinguishes absence from uncertainty

### Ownership

This file owns qualified owner-call lifecycle and restart decision.

### Does not own

This file does not own authorizing work or turning queue acceptance into a receipt.

### Invariants

After interruption distinguish proven undispatched intent, provider-confirmed absence under an appropriate consistency boundary, and missing evidence. Queue loss with persisted intent is a coverage failure, not proof of absence. Only original identity may resume after revalidating current admission and provider idempotency.

### Integration

~~~text
Durable admission and owner adapter
   ↓
Interrupted dispatch distinguishes absence from uncertainty
   ↓
Runtime restart reconciler
~~~

### Scalability

Page unresolved intents without redispatching from queue membership alone.

### Determinism

Freeze scope, original operation, intent revision and checkpoint before handoff.

### Resource safety

No altered intent on restart; unresolved remains unknown.

### Errors

QueueCoverageLost, IntentRevisionMismatch, OwnerOutcomeUnknown.

### Serialization

Operation/scope, intent revision, dispatch checkpoint and owner outcome evidence kind.

### Testing

**Proposed; NotRun.** Interrupt before dispatch and after owner persistence. Reuse recovered original result once; missing queue plus unavailable owner does not cause second dispatch.
