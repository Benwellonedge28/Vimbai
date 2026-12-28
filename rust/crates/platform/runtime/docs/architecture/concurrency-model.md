# Concurrency model

**Contract:** TRUST4-RT-01 · **Owner lane:** Runtime · **Status:** Proposed; runtime verification NotRun.

**Source:** [47. Documentation architecture, line 2024](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/runtime/RUNTIME-DESIGN.md#L2024). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Reserve per-scope capacity then acquire versioned runnable lease; use cooperative cancellation and bounded admission before execution. Stage owner effects outside scheduler-internal locks.

## Authority and compatibility

Runtime owns coordination and resource accounting only; it never grants domain authority or creates a posting. This path is a design proposal for the pinned layout.

Use safe Rust for future implementation. Preserve task identity, scoped leases and classified outcomes through compatible changes.

## Failure and recovery contract

ConcurrencyBudgetExhausted yields explicit defer or refusal; no unaccounted task.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-RT-01-A1)

Two independent scopes with identical job IDs compete under caps: one cannot consume the other tenant’s reservation.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Scoped admission and bounded drain

### Ownership

This file owns native child-task reservation and drain disposition.

### Does not own

This file does not own domain authorization or interpreting an in-flight effect as a commit.

### Invariants

Qualified drain closes admission for the affected scope, then joins children or records explicit unresolved work at deadline. Release each local reservation once even if owner outcome remains unknown. Queue exhaustion explicitly defers or refuses without losing accepted jobs.

### Integration

~~~text
Scope controller and admission policy
   ↓
Scoped admission and bounded drain
   ↓
Native executor and drain supervisor
~~~

### Scalability

Separate queue and active budgets with cross-scope fairness; one scope cannot consume another's reserved slots.

### Determinism

Pin policy revision, scope, lease generation and monotonic deadline.

### Resource safety

Use safe Rust and cooperative cancellation; do not hold scheduler locks across owner calls.

### Errors

BudgetExhausted, DrainDeadlineReached, OwnerResultUnknown.

### Serialization

Scoped reservation, worker generation, local checkpoint, released resources and separate owner status.

### Testing

**Proposed; NotRun.** Drain scope A with one unknown effect. B continues; A's local slot releases once and unknown effect is not reported complete.
