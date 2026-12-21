# Ownership

This file owns the certification module surface contract for Reporting `certification`. The planned target `src/certification/mod.rs` appears in the [pinned master](../../REPORTING-DESIGN.md) at source line 2345.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Generated, reviewed, approved, issued and distributed are independent states. A material change creates a new edition and approval. Issued history stays immutable with qualified correction references; verification is scoped. Expose only declared child interfaces: `assurance_statement_binding.rs`, `attestation_binding.rs`, `authorised_signatory_binding.rs`, `certificate_reference.rs`, `certification_context.rs`, `certification_requirement.rs`, `certification_revocation.rs`, `certification_verification.rs`, `signature_binding.rs`. Import does not render, publish, transmit or grant access.

# Integration

```text
qualified report edition, review and approval
   ↓
certification module surface
   ↓
issued edition and qualified audience
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible certification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `AudienceMismatch`, `IssueDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `ApprovalReceipt`, `RequiredReview`, `PolicyEdition`, `Audience`, `PublicationReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G](../../REPORTING-ACCEPTANCE-155.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L2345) declares this planned module, not an active implementation. Extend [G](../../REPORTING-ACCEPTANCE-155.md#g) using isolated synthetic fixtures only.

Reports R1 and R2 share title but differ in frozen parameters or source cut. Refuse R1 certification for R2 and keep allowed historical reads of immutable R1.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
