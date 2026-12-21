# Ownership

This file owns the fiscalisation / offline module surface contract for Taxation `fiscalisation/offline`. The planned target `src/fiscalisation/offline/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2330.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2330](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2330).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Preparation, validation, submission, authority acknowledgment, acceptance and financial settlement remain independent. Bind any qualified authority response to exact taxpayer, period, jurisdiction and submitted edition. No real submission or external action from a draft. Expose mapped local interfaces: `deferred_submission.rs`, `fiscal_sequence_reconciliation.rs`, `fiscalisation_recovery.rs`, `permitted_offline_issuance.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves provisional document/source record and supplied fiscal review status/receipt metadata, no offline issuance or authority acceptance operation. Import changes no financial or authority state. Exact direct Rust planned child contracts: permitted_offline_issuance.rs, deferred_submission.rs, fiscal_sequence_reconciliation.rs, fiscalisation_recovery.rs. Direct owner-local child contracts: `deferred_submission.rs.md`, `fiscal_sequence_reconciliation.rs.md`, `fiscalisation_recovery.rs.md`, `permitted_offline_issuance.rs.md`.

# Integration

```text
qualified tax computation and authorized policy context
   ↓
fiscalisation / offline module surface
   ↓
prepared forms and independently verified authority evidence
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible fiscalisation / offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionUnverified`, `AuthorityAckMissing`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `TaxPeriod`, `ReturnId`, `ReturnEdition`, `SubmissionRef`, `AcknowledgementRef`, `AcceptanceRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E](../../../TAXATION-ACCEPTANCE-162.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two fictional offline fiscal records share number label but different original edition IDs; one pending authority observation. Reader preserves both no issuance.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
