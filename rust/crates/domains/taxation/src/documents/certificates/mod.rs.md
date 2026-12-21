# Ownership

This file owns the documents / certificates module surface contract for Taxation `documents/certificates`. The planned target `src/documents/certificates/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2279.

Exact planned placement: [pinned master](../../../TAXATION-DESIGN.md) at source line 2279; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Preparation, validation, submission, authority acknowledgment, acceptance and financial settlement remain independent. Bind any qualified authority response to exact taxpayer, period, jurisdiction and submitted edition. No real submission or external action from a draft. Expose mapped local interfaces: `certificate_verification.rs`, `exemption_certificate.rs`, `tax_clearance_certificate.rs`, `tax_registration_certificate.rs`, `tax_residence_certificate.rs`, `withholding_certificate.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Expose the different certificate reference categories and their supplied evidence editions without inferring their legal applicability or official verification. Direct child contracts: `certificate_verification.rs`, `exemption_certificate.rs`, `tax_clearance_certificate.rs`, `tax_registration_certificate.rs`, `tax_residence_certificate.rs`, `withholding_certificate.rs`.

# Integration

```text
qualified tax computation and authorized policy context
   ↓
documents / certificates module surface
   ↓
prepared forms and independently verified authority evidence
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible documents / certificates module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionUnverified`, `AuthorityAckMissing`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `TaxPeriod`, `ReturnId`, `ReturnEdition`, `SubmissionRef`, `AcknowledgementRef`, `AcceptanceRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic stationery business records contain registration certificate C1 and another certificate C2 with different supplied editions; read both distinctly with no inferred status.

Apply [E](../../../TAXATION-ACCEPTANCE-162.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
