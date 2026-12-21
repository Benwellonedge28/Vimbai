# Ownership

This file owns the signature envelope contract for Valuation `integrity`. The planned target `src/integrity/signature_envelope.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at source line 1166.

Exact planned placement: [pinned master](../../VALUATION-DESIGN.md) at source line 1166; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Match asset, unit of account, rights and time independently from price availability. Request qualification cannot create holdings or certify evidence. For signature envelope, bind the integrity record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Reconciliation rule: Valuation input evidence-envelope metadata preserves source asset/edition and owner-supplied opaque evidence result independently of observed price.

# Integration

```text
explicit asset identifier and authorized input set
   ↓
signature envelope
   ↓
valuation request qualification
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible signature envelope work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubjectMismatch`, `MissingEvidence`, `UnqualifiedBasis`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `scope_id`, `input_snapshot`, `evidence_ref`, `basis_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic valuation input A edition 2 references E from edition 1; preserve both and current evidence unresolved.

Apply [V01](../../VALUATION-ACCEPTANCE-166.md#v01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
