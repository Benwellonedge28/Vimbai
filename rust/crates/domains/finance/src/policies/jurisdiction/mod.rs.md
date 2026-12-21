# Ownership

This file owns the policies / jurisdiction module surface contract for Finance `policies/jurisdiction`. The planned target `src/policies/jurisdiction/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 442.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

A placeholder, estimate, measured zero and missing result have distinct tags. No result event authorizes an effect or expands disclosure rights. Expose only the mapped local interfaces: `applicability.rs`, `compliance_binding.rs`, `financing_restrictions.rs`, `taxation_binding.rs`. Importing the module makes no provider call and records no financial effect.

Applicability records refer to externally supplied rule edition and scope; missing rule is not absence of restriction.

# Integration

```text
authorized measurements, state change evidence and display rules
   ↓
policies / jurisdiction module surface
   ↓
scoped monitoring and authorized next-step review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible policies / jurisdiction module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnqualified`, `DisclosureDenied`, `EditionSuperseded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observed_at`, `meaning_kind`, `basis_edition`, `access_ref`, `original_event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A supplied rule for region A is queried in region B; return applicability unknown, not a permissive result.

Apply [F05](../../../FINANCE-ACCEPTANCE-166.md#f05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
