# Ownership

This file owns the planned `src/resources/workload/mod.rs` responsibility listed in the [Database design](../../../DATABASE-DESIGN.md). Account for workload classes with explicit admission and cancellation semantics; no privileged bypass via relabeling.

No Rust source exists here at the verified baseline.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2955; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Account for workload classes with explicit admission and cancellation semantics; no privileged bypass via relabeling. Evaluate the relevant `BudgetRevision, WorkloadClass, ScopedLeaseId, UnitCount, ResourceState` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Workload records distinguish queued, active and complete task counts. Direct child contracts: `backpressure_binding.rs`, `backup_budget.rs`, `maintenance_budget.rs`, `query_budget.rs`, `write_budget.rs`.

# Integration

```text
Scoped request and resource budget generation
   ↓
Database adapter resources/workload/mod
   ↓
Bounded work admission or resumable backpressure
```

Preserve the legacy route until equivalence is verified. Do not fall back to another store or weaker semantics on insufficiency.

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `CapacityUnavailable, LeaseExpired or Incomplete` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `BudgetRevision, WorkloadClass, ScopedLeaseId, UnitCount, ResourceState` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

File-specific proposed acceptance (NotRun): Three queued, one active, zero complete is not four completed tasks.

Run [DB108-09](../../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-09) and focused positive/negative checks for this rule: Account for workload classes with explicit admission and cancellation semantics; no privileged bypass via relabeling. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
