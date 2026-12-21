# Ownership

This file owns the guarantees module surface contract for Banking `guarantees`. The planned target `src/guarantees/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 1899.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Read and record only evidence; initiation, custody, execution and legally binding orders are out of scope. Distinguish authorization, instruction, clearing, booked, reversal and externally verified settlement. FX needs qualified direction and source; initial amount cannot prove conversion. Expose declared child interfaces: `bank_guarantee_reference.rs`, `bill_of_exchange_reference.rs`, `discrepancy_observation.rs`, `documentary_collection_reference.rs`, `financing_status_observation.rs`, `guarantee_beneficiary_reference.rs`, `guarantee_claim_reference.rs`, `guarantee_expiry_reference.rs`, `guarantee_fee_observation.rs`, `guarantee_history.rs`, `guarantee_issuer_reference.rs`, `guarantee_status_observation.rs`, `letter_of_credit_reference.rs`, `settlement_observation.rs`, `trade_document_reference.rs`, `trade_finance_reconciliation.rs`, `trade_finance_relationship.rs`. Import is inert and cannot approve or move money.

# Integration

```text
authorized observations from bank/payment sources
   ↓
guarantees module surface
   ↓
settlement evidence and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible guarantees module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `QuoteMissing`, `SourceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `SourceRef`, `InstrumentId`, `OperationId`, `Amount`, `Currency`, `Direction`, `ValueDate`, `SettlementRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F](../../BANKING-ACCEPTANCE-157.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L1899) declares this planned module, not an active implementation. Extend [F](../../BANKING-ACCEPTANCE-157.md#f) using isolated synthetic fixtures only.

A cleared source label does not verify an independently called guarantee or settlement. Retain contingent/unconfirmed state without changing commitment.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
