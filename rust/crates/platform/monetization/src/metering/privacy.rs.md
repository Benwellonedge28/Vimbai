# Ownership

This file owns the privacy contract for Monetization `metering`. The planned target `src/metering/privacy.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1523.

Exact planned placement: [pinned master](../../MONETIZATION-DESIGN.md) at source line 1523; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Consume resource observations once, with scope and effective window. Operational allowance does not cap legitimate local accounting data or change financial semantics. For privacy, use current scoped authority and explicit policy edition; cached or commercial status cannot broaden rights. Redact private details in failure and diagnostics.

Reconciliation rule: Administrative usage summary records explicitly supplied aggregate category and measured interval; no individual transaction records are required for a count-only report.

# Integration

```text
authorized subscription scope and verified usage observations
   ↓
privacy
   ↓
commercial capacity evaluation
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible privacy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `UsageScopeMismatch`, `WindowUnresolved`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `metric_id`, `budget_edition`, `usage_window`, `observation_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic usage summary category Reports has aggregate count 4 over interval I and no individual descriptions; report preserves count and scope without fabricating item descriptions.

Apply [M05](../../MONETIZATION-ACCEPTANCE-168.md#m05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
