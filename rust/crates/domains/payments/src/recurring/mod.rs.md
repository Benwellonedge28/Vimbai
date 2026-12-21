# Ownership

This file owns the recurring module surface contract for Payments `recurring`. The planned target `src/recurring/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1457.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

These modules ingest evidence only. Authorization, observed capture, booked cash, clearing, settled funds, application and posting remain distinct. A mixed tender records each amount/source and explicit unknown or residual. No instrument issuance, external capture, debit, refund, transfer or remittance execution. Expose declared child interfaces: `cancelled_mandate_binding.rs`, `duplicate_occurrence.rs`, `expected_payment_schedule.rs`, `mandate_reference_binding.rs`, `missed_payment.rs`, `observed_occurrence.rs`, `occurrence_identity.rs`, `recurring_payment_reconciliation.rs`, `recurring_payment_reference.rs`, `scheduler_binding.rs`, `subscription_reference_binding.rs`, `variable_payment.rs`. Import is inert and cannot approve or move money.

Expected recurrence and independently observed occurrence are distinct; occurrence identity retains the schedule instance rather than extrapolating receipt from due date.

# Integration

```text
qualified channel and owner observations
   ↓
recurring module surface
   ↓
read-only tender and evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible recurring module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StageUnverified`, `TenderMismatch`, `SettlementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `TenderKind`, `OwnerRef`, `OriginalSourceRef`, `Amount`, `Currency`, `ValueDate`, `ProviderReceipt`, `Stage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A schedule references monthly USD20 for E1 and E2, only E1 has source receipt. Record one observation with E1 reference; E2 stays expected, no combined USD40 settled.

Apply [N](../../PAYMENTS-ACCEPTANCE-158.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
