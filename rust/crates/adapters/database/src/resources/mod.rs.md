# Ownership

This file owns the planned `src/resources/mod.rs` responsibility listed in the [Database design](../../DATABASE-DESIGN.md). Compose typed resources and derived backpressure; never weaken correctness to meet throughput targets.

No Rust source exists here at the verified baseline.

[postgres.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/postgres.rs) checks pool capacity when returning a successful client. Connection admission is a distinct proposed control and must not remove native scoped worker execution or change financial isolation.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 2928; design only, not implementation or execution evidence.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Compose typed resources and derived backpressure; never weaken correctness to meet throughput targets. Evaluate the relevant `BudgetRevision, WorkloadClass, ScopedLeaseId, UnitCount, ResourceState` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Resource demand, measured availability and admitted work remain distinct typed observations. Exact direct child contracts: `connections/mod.rs`, `memory/mod.rs`, `resource_budget.rs`, `resource_context.rs`, `resource_usage.rs`, `storage/mod.rs`, `workload/mod.rs`.

# Integration

```text
Scoped request and resource budget generation
   ↓
Database adapter resources/mod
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

File-specific proposed acceptance (NotRun): Available budget 5 resource units; request A estimates 3 and request B estimates 4. If A admitted, B remains pending and no data semantics change.

Run [DB108-09](../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-09) and focused positive/negative checks for this rule: Compose typed resources and derived backpressure; never weaken correctness to meet throughput targets. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
