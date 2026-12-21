# Ownership

This file owns the diagnostic contract for Commodities `diagnostics`. The planned target `src/diagnostics/diagnostic.rs` appears in the [pinned master](../../COMMODITIES-DESIGN.md) at source line 1096.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition.

# Invariants

Historical copies preserve original units, descriptor identities and approved data. Edited local labels cannot change prior source definitions or imply availability. For diagnostic, keep independent source evidence, lineage and verification status. Valid syntax, supplier claims and partial matches never mark acceptance by themselves.

An administrative diagnostic preserves its source record and edition, reason and unresolved status independently of the rendered label.

# Integration

```text
frozen descriptor edition and scoped crosswalk
   ↓
diagnostic
   ↓
read-only compatibility and migration review
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible diagnostic work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `HistoricalEditionUnavailable`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `target_revision`, `as_of`, `raw_code`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two diagnostics have the same message but refer to separate editions; retain both and do not infer commodity availability.

Apply [K04](../../COMMODITIES-ACCEPTANCE-172.md#k04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
