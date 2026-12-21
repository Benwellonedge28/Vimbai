# Ownership

This file owns the penalties module surface contract for Taxation `penalties`. The planned target `src/penalties/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2055.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Expired or disputed obligation status does not prove adjudication. Payments received, externally confirmed, applied and recognized are independent. Refund, correction or penalty candidates are inert; no actual remittance, appeal or filing is executed. Preserve original assessed amounts and explicit signed delta. Expose exactly these nine direct local interfaces: `incorrect_return_penalty.rs`, `late_filing_penalty.rs`, `late_payment_penalty.rs`, `penalty_assessment.rs`, `penalty_definition.rs`, `penalty_reconciliation.rs`, `penalty_reduction.rs`, `penalty_waiver.rs`, `underpayment_penalty.rs`. The eight interest contracts are separate sibling dependencies under `src/interest/`: `compound_interest_binding.rs`, `interest_assessment.rs`, `interest_period.rs`, `interest_rate_binding.rs`, `interest_reconciliation.rs`, `late_payment_interest.rs`, `refund_interest.rs`, `tax_interest_definition.rs`. Importing these descriptors does not activate policy or perform an external action. The penalties facade neither re-exports these sibling modules as children nor owns their results.

# Integration

```text
qualified original assessed records and owner receipts
   ↓
penalties module surface
   ↓
reconciled assessment movements and case review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible penalties module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2055) declares this planned module, not an active implementation. Extend [F](../../TAXATION-ACCEPTANCE-162.md#f) using isolated synthetic fixtures only.

An observed payment cannot close an independently scoped charge without matching application evidence. A repeated receipt does not apply twice.

**NotRun.** The direct-child set equals the nine pinned penalty leaf names; the eight independently owned interest leaves are separate sibling references, not exports of the penalties facade. Reject an extra child or wrong-owner reference without changing any assessed record. Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
