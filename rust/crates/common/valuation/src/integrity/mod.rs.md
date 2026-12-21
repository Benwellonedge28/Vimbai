# Ownership

This file owns the integrity module surface contract for Valuation `integrity`. The planned target `src/integrity/mod.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at source line 1163.

Exact planned placement: [pinned master](../../VALUATION-DESIGN.md) at source line 1163; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Match asset, unit of account, rights and time independently from price availability. Request qualification cannot create holdings or certify evidence. Expose only the mapped local interfaces: `canonical_representation.rs`, `digest_reference.rs`, `integrity_verification.rs`, `manifest_validation.rs`, `signature_envelope.rs`. Importing the module makes no provider call and records no financial effect.

Reconciliation rule: Valuation evidence read facade exposes source records and separately observed evidence grades without claiming actual qualified value from incomplete metadata. Direct child contracts: `canonical_representation.rs`, `digest_reference.rs`, `integrity_verification.rs`, `manifest_validation.rs`, `signature_envelope.rs`.

# Integration

```text
explicit asset identifier and authorized input set
   ↓
integrity module surface
   ↓
valuation request qualification
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible integrity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubjectMismatch`, `MissingEvidence`, `UnqualifiedBasis`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `scope_id`, `input_snapshot`, `evidence_ref`, `basis_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fictional asset descriptor has observed price but external grade unavailable; result retains price observation and valuation qualification unresolved.

Apply [V01](../../VALUATION-ACCEPTANCE-166.md#v01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
