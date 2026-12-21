# Ownership

This file owns the compliance module surface contract for Npo `compliance`. The planned target `src/compliance/mod.rs` appears in the [pinned master](../../NPO-DESIGN.md) at source line 1854.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:1854](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L1854).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Track observed versus projected impact and denominator completeness. Report issue and independent acceptance are separate; do not claim attestations from automatic calculation. Expose the mapped local interfaces: `charitable_registration_binding.rs`, `compliance_calendar_binding.rs`, `compliance_context.rs`, `compliance_evidence.rs`, `cross_border_funding_binding.rs`, `donor_due_diligence_binding.rs`, `fundraising_authorisation_binding.rs`, `grant_compliance_binding.rs`, `regulatory_filing_binding.rs`, `reporting_obligation.rs`, `sanctions_screening_binding.rs`, `tax_exemption_binding.rs`. Merely importing the module performs no persistence, notification or payment.

**File-specific invariant:** Inert owner-local facade preserves named supplied rule/review descriptors and original programme/source edition metadata, no regulatory opinion or assessment. Import changes no financial or authority state. Exact direct Rust planned child contracts: compliance_context.rs, charitable_registration_binding.rs, regulatory_filing_binding.rs, fundraising_authorisation_binding.rs, grant_compliance_binding.rs, donor_due_diligence_binding.rs, cross_border_funding_binding.rs, sanctions_screening_binding.rs, tax_exemption_binding.rs, reporting_obligation.rs, compliance_calendar_binding.rs, compliance_evidence.rs. Direct owner-local child contracts: `charitable_registration_binding.rs.md`, `compliance_calendar_binding.rs.md`, `compliance_context.rs.md`, `compliance_evidence.rs.md`, `cross_border_funding_binding.rs.md`, `donor_due_diligence_binding.rs.md`, `fundraising_authorisation_binding.rs.md`, `grant_compliance_binding.rs.md`, `regulatory_filing_binding.rs.md`, `reporting_obligation.rs.md`, `sanctions_screening_binding.rs.md`, `tax_exemption_binding.rs.md`.

# Integration

```text
qualified outcomes, reporting framework and reviewed evidence
   ↓
compliance module surface
   ↓
authorized stakeholders and oversight review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible compliance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two fictional compliance descriptors share title but distinct source programme IDs and review coverage. Reader does not certify compliance.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n05`. This is design qualification only; execution and owner acceptance remain NotRun.
