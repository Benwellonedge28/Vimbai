# Ownership

This file owns the adjustments module surface contract for Taxation `adjustments`. The planned target `src/adjustments/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2530.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Expired or disputed obligation status does not prove adjudication. Payments received, externally confirmed, applied and recognized are independent. Refund, correction or penalty candidates are inert; no actual remittance, appeal or filing is executed. Preserve original assessed amounts and explicit signed delta. Expose mapped local interfaces: `adjustment_authority.rs`, `adjustment_evidence.rs`, `adjustment_identity.rs`, `adjustment_reason.rs`, `assessment_adjustment.rs`, `classification_correction.rs`, `credit_note_adjustment.rs`, `debit_note_adjustment.rs`, `ledger_reversal_binding.rs`, `original_determination_reference.rs`, `original_rule_version.rs`, `partial_reversal.rs`, `period_correction.rs`, `rate_correction.rs`, `relief_correction.rs`, `reversal_determination.rs`, `reversal_receipt.rs`, `reversal_reconciliation.rs`, `tax_adjustment.rs`, `tax_reversal_request.rs`. Importing them does not activate policy or perform an external action.

# Integration

```text
qualified original assessed records and owner receipts
   ↓
adjustments module surface
   ↓
reconciled assessment movements and case review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible adjustments module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2530) declares this planned module, not an active implementation. Extend [F](../../TAXATION-ACCEPTANCE-162.md#f) using isolated synthetic fixtures only.

USD6 observed against USD10 stays unapplied until exact owner receipt. Once matched USD4 remains; replay does not reduce it again.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
