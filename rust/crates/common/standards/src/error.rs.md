## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`StandardsError`, each with a fixed code. A title two bodies use is `Ambiguous` with each; no edition applying is `NotApplicable`, never the first edition to hand.

# Ownership

This file owns the error contract for Standards `src`. The planned target `src/error.rs` appears in the [pinned master](../STANDARDS-DESIGN.md) at source line 369.


Exact planned placement: [pinned master](../STANDARDS-DESIGN.md) at source line 369; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting.

# Invariants

A reference identifies a publication and edition; name similarity or catalogue presence is not authority or adoption. Keep absent and ambiguous IDs distinct. For error, bound the src record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Reconciliation rule: Unsupported edition and absent reference are distinct errors in standards lookup.

# Integration

```text
verified publisher identity and controlled catalogue records
   ↓
error
   ↓
standards catalogue and common consumers
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityUnverified`, `UnknownEdition`, `AmbiguousReference`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `authority_ref`, `standard_id`, `edition_ref`, `semantic_owner`, `reference_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Two requests respectively name missing standard and unsupported edition of known standard; return distinct diagnoses.

Apply [S01](../STANDARDS-ACCEPTANCE-172.md#s01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
