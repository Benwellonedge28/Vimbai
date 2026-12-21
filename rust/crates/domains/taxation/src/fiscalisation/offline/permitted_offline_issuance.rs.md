# Ownership

This file owns the permitted offline issuance contract for Taxation `fiscalisation/offline`. The planned target `src/fiscalisation/offline/permitted_offline_issuance.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2331.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2331](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2331).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Preparation, validation, submission, authority acknowledgment, acceptance and financial settlement remain independent. Bind any qualified authority response to exact taxpayer, period, jurisdiction and submitted edition. No real submission or external action from a draft. Qualify permitted offline issuance under current purpose, scope and independent authority; minimize sensitive visible data and never infer consent or fulfillment from a cached status.

**File-specific invariant:** File-specific design boundary preserves opaque supplied offline issuance review reference and original document edition, no actual issuance, authority decision or fiscal submission. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
qualified tax computation and authorized policy context
   ↓
permitted offline issuance
   ↓
prepared forms and independently verified authority evidence
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible permitted offline issuance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two mock offline invoice records share number label but differ original scope/edition and only one supplied review pointer. Reader reports metadata coverage without issuing.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
