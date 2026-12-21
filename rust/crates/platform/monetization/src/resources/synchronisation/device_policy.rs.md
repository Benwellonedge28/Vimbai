# Ownership

This file owns the device policy contract for Monetization `resources/synchronisation`. The planned target `src/resources/synchronisation/device_policy.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1476.

Exact repository placement verified against [pinned master](../../../MONETIZATION-DESIGN.md) line 1476 for `rust/crates/platform/monetization/src/resources/synchronisation/device_policy.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Consume resource observations once, with scope and effective window. Operational allowance does not cap legitimate local accounting data or change financial semantics. For device policy, pin the resources / synchronisation record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Reconciliation rule: Device resource policy metadata describes a named policy edition and observed resource usage, without inferring protected eligibility from a device label or changing authorized local records.

# Integration

```text
authorized subscription scope and verified usage observations
   ↓
device policy
   ↓
commercial capacity evaluation
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible device policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `UsageScopeMismatch`, `WindowUnresolved`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `metric_id`, `budget_edition`, `usage_window`, `observation_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic policy descriptors have equal device display names but distinct resource scope IDs; one has usage report and another lacks it, so the view retains both scopes and unknown second usage.

Case trace: [m05](../../../MONETIZATION-ACCEPTANCE-168.md#m05).

Apply [M05](../../../MONETIZATION-ACCEPTANCE-168.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
