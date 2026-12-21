# Ownership

This file owns the settlement module surface contract for Taxation `settlement`. The planned target `src/settlement/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2002.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2002](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2002).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Expired or disputed obligation status does not prove adjudication. Payments received, externally confirmed, applied and recognized are independent. Refund, correction or penalty candidates are inert; no actual remittance, appeal or filing is executed. Preserve original assessed amounts and explicit signed delta. Expose mapped local interfaces: `authority_receipt_binding.rs`, `instalment_payment.rs`, `ledger_payment_binding.rs`, `overpayment.rs`, `partial_payment.rs`, `payment_allocation.rs`, `payment_evidence_binding.rs`, `payment_obligation_binding.rs`, `settlement_context.rs`, `settlement_reconciliation.rs`, `settlement_reference.rs`, `settlement_request.rs`, `settlement_reversal.rs`, `uncertain_settlement.rs`, `underpayment.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves original obligation, supplied payment observation, allocation and receipt metadata independently, no actual settlement. Import changes no financial or authority state. Exact direct Rust planned child contracts: settlement_context.rs, settlement_request.rs, settlement_reference.rs, payment_obligation_binding.rs, payment_evidence_binding.rs, ledger_payment_binding.rs, authority_receipt_binding.rs, partial_payment.rs, instalment_payment.rs, overpayment.rs, underpayment.rs, payment_allocation.rs, settlement_reversal.rs, uncertain_settlement.rs, settlement_reconciliation.rs. Direct owner-local child contracts: `authority_receipt_binding.rs.md`, `instalment_payment.rs.md`, `ledger_payment_binding.rs.md`, `overpayment.rs.md`, `partial_payment.rs.md`, `payment_allocation.rs.md`, `payment_evidence_binding.rs.md`, `payment_obligation_binding.rs.md`, `settlement_context.rs.md`, `settlement_reconciliation.rs.md`, `settlement_reference.rs.md`, `settlement_request.rs.md`, `settlement_reversal.rs.md`, `uncertain_settlement.rs.md`, `underpayment.rs.md`.

# Integration

```text
qualified original assessed records and owner receipts
   ↓
settlement module surface
   ↓
reconciled assessment movements and case review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible settlement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `ApplicationUnknown`, `AdjustmentDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AssessmentId`, `OriginalOperationId`, `Currency`, `ExactAmount`, `SettlementRef`, `ApplicationRef`, `AdjustmentRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F](../../TAXATION-ACCEPTANCE-162.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic allocations share amount but source obligation IDs differ and one missing independent receipt. Reader preserves unresolved coverage, no transfer or filing.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#f`. This is design qualification only; execution and owner acceptance remain NotRun.
