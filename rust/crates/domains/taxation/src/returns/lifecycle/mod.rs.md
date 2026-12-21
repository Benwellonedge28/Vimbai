# Ownership

This file owns the returns / lifecycle module surface contract for Taxation `returns/lifecycle`. The planned target `src/returns/lifecycle/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1907.

Exact planned location: [pinned master](../../../TAXATION-DESIGN.md) line 1907; design only, not implementation or execution evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Preparation, validation, submission, authority acknowledgment, acceptance and financial settlement remain independent. Bind any qualified authority response to exact taxpayer, period, jurisdiction and submitted edition. No real submission or external action from a draft. Expose mapped local interfaces: `accepted.rs`, `amended.rs`, `approved.rs`, `draft.rs`, `prepared.rs`, `rejected.rs`, `reviewed.rs`, `submitted.rs`, `superseded.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Return lifecycle facade projects submitted, internally approved, accepted and rejected observations separately with exact revision keys. Exact direct child contracts: `accepted.rs`, `amended.rs`, `approved.rs`, `draft.rs`, `prepared.rs`, `rejected.rs`, `reviewed.rs`, `submitted.rs`, `superseded.rs`.

# Integration

```text
qualified tax computation and authorized policy context
   ↓
returns / lifecycle module surface
   ↓
prepared forms and independently verified authority evidence
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible returns / lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionUnverified`, `AuthorityAckMissing`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `TaxPeriod`, `ReturnId`, `ReturnEdition`, `SubmissionRef`, `AcknowledgementRef`, `AcceptanceRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Return R1 submitted and R2 approved must not produce acceptance status; show each state and exact linked revision.

Apply [E](../../../TAXATION-ACCEPTANCE-162.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
