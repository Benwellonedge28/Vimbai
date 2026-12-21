# Ownership

This file owns the error contract for Valuation `src`. The planned target `src/error.rs` appears in the [pinned master](../VALUATION-DESIGN.md) at pinned source line 397.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Match asset, unit of account, rights and time independently from price availability. Request qualification cannot create holdings or certify evidence. For error, bind the src record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Distinguish incompatible asset identity/basis, missing measurement evidence and typed unfinished work; error projection must not return a qualified value.

# Integration

```text
explicit asset identifier and authorized input set
   ↓
error
   ↓
valuation request qualification
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubjectMismatch`, `MissingEvidence`, `UnqualifiedBasis`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `scope_id`, `input_snapshot`, `evidence_ref`, `basis_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Submit equally valued assets with different owner/source IDs; report mismatch with scoped provenance and no numerical substitution. Missing quote is independently classified.

Shared acceptance context: Apply [V01](../VALUATION-ACCEPTANCE-166.md#v01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
