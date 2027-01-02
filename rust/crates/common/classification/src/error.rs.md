## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`ClassificationError`, each with a fixed code. A scheme edition the register does not hold is `EditionUnavailable`, never an empty answer; a category of a scheme nobody checked is `Unverified` when it is relied on.

# Ownership

This file owns the error contract for Classification `src`. The planned target `src/error.rs` appears in the [pinned master](../CLASSIFICATION-DESIGN.md) at source line 384.


Exact planned placement: [pinned master](../CLASSIFICATION-DESIGN.md) at source line 384; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. For error, bound the src record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Reconciliation rule: Different classification diagnostics retain exact record identity and reason.

# Integration

```text
approved catalogue scheme and underlying semantic references
   ↓
error
   ↓
classification lookup
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): One synthetic code missing and another ambiguous produces separate failure categories with corresponding reference.

Apply [L01](../CLASSIFICATION-ACCEPTANCE-172.md#l01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
