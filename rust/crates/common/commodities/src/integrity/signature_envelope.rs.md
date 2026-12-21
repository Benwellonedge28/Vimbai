# Ownership

This file owns the signature envelope contract for Commodities `integrity`. The planned target `src/integrity/signature_envelope.rs` appears in the [pinned master](../../COMMODITIES-DESIGN.md) at source line 1052.

Exact planned placement: [pinned master](../../COMMODITIES-DESIGN.md) at source line 1052; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition.

# Invariants

Historical copies preserve original units, descriptor identities and approved data. Edited local labels cannot change prior source definitions or imply availability. For signature envelope, bound the integrity record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Reconciliation rule: Catalogue evidence-envelope metadata references opaque external owner result and exact commodity descriptor edition separately.

# Integration

```text
frozen descriptor edition and scoped crosswalk
   ↓
signature envelope
   ↓
read-only compatibility and migration review
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible signature envelope work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `HistoricalEditionUnavailable`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `target_revision`, `as_of`, `raw_code`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture descriptor C edition 2 includes external evidence ID E from edition 1; preserve old evidence reference and current evidence unknown.

Apply [K04](../../COMMODITIES-ACCEPTANCE-172.md#k04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
