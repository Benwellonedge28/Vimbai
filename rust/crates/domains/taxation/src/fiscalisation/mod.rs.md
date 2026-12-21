# Ownership

This file owns the fiscalisation module surface contract for Taxation `fiscalisation`. The planned target `src/fiscalisation/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2308.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2308](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2308).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Preparation, validation, submission, authority acknowledgment, acceptance and financial settlement remain independent. Bind any qualified authority response to exact taxpayer, period, jurisdiction and submitted edition. No real submission or external action from a draft. Expose mapped local interfaces: `authority/`, `fiscal_context.rs`, `fiscal_document_reference.rs`, `fiscal_requirement.rs`, `invoicing/`, `offline/`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves original fiscal document identity, source edition, offline observation and supplied independent authority-response references. Import changes no financial or authority state. Exact direct Rust planned child contracts: fiscal_context.rs, fiscal_requirement.rs, fiscal_document_reference.rs, invoicing/mod.rs, authority/mod.rs, offline/mod.rs. Direct owner-local child contracts: `authority/mod.rs.md`, `fiscal_context.rs.md`, `fiscal_document_reference.rs.md`, `fiscal_requirement.rs.md`, `invoicing/mod.rs.md`, `offline/mod.rs.md`.

# Integration

```text
qualified tax computation and authorized policy context
   ↓
fiscalisation module surface
   ↓
prepared forms and independently verified authority evidence
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible fiscalisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionUnverified`, `AuthorityAckMissing`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `TaxPeriod`, `ReturnId`, `ReturnEdition`, `SubmissionRef`, `AcknowledgementRef`, `AcceptanceRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E](../../TAXATION-ACCEPTANCE-162.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy fiscalisation records display accepted label but only one has authority receipt pointer for its edition. Reader shows unknown vs linked no submission.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
