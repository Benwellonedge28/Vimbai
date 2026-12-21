# Ownership

This file owns the electronic invoice contract contract for Taxation `fiscalisation/invoicing`. The planned target `src/fiscalisation/invoicing/electronic_invoice_contract.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2315.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Preparation, validation, submission, authority acknowledgment, acceptance and financial settlement remain independent. Bind any qualified authority response to exact taxpayer, period, jurisdiction and submitted edition. No real submission or external action from a draft. Attach electronic invoice contract to the exact fiscalisation / invoicing record, retain source edition and distinguish observation, approval and independent evidence.

Represent exact invoice identifier, edition and source reference separately from format validation outcome.

# Integration

```text
qualified tax computation and authorized policy context
   ↓
electronic invoice contract
   ↓
prepared forms and independently verified authority evidence
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible electronic invoice contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionUnverified`, `AuthorityAckMissing`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `TaxPeriod`, `ReturnId`, `ReturnEdition`, `SubmissionRef`, `AcknowledgementRef`, `AcceptanceRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic well-formed invoice D1 has no issuer acceptance; contract returns valid format only.

Apply [E](../../../TAXATION-ACCEPTANCE-162.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
