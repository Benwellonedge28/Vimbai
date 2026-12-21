# Ownership

This file owns the sanctions screening binding contract for Npo `compliance`. The planned target `src/compliance/sanctions_screening_binding.rs` appears in the [pinned master](../../NPO-DESIGN.md) at source line 1862.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:1862](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L1862).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Track observed versus projected impact and denominator completeness. Report issue and independent acceptance are separate; do not claim attestations from automatic calculation. For sanctions screening binding, pin the compliance record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

**File-specific invariant:** File-specific design boundary preserves opaque supplied review reference and original programme/case edition, no screening, actual determination or external submission. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
qualified outcomes, reporting framework and reviewed evidence
   ↓
sanctions screening binding
   ↓
authorized stakeholders and oversight review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible sanctions screening binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientObservation`, `UnapprovedDisclosure`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `indicator_edition`, `cohort_cutoff`, `observed_result_ref`, `report_revision`, `publication_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N05](../../NPO-ACCEPTANCE-165.md#n05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy compliance-review descriptors share title but distinct source case IDs; one pending result. Reader records metadata and no screening.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n05`. This is design qualification only; execution and owner acceptance remain NotRun.
