# Ownership

This file owns the registry contract for Monetization `metering`. The planned target `src/metering/registry.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1511.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Consume resource observations once, with scope and effective window. Operational allowance does not cap legitimate local accounting data or change financial semantics. For registry, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness.

Measurement descriptors preserve unit, scope and edition, independent of measured quantity.

# Integration

```text
authorized subscription scope and verified usage observations
   ↓
registry
   ↓
commercial capacity evaluation
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `UsageScopeMismatch`, `WindowUnresolved`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `metric_id`, `budget_edition`, `usage_window`, `observation_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Meter M1 counts stored bytes and M2 counts items; a usage record for M1 cannot be relabelled as item count.

Apply [M05](../../MONETIZATION-ACCEPTANCE-168.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
