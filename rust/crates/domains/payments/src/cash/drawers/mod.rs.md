# Ownership

This file owns the cash / drawers module surface contract for Payments `cash/drawers`. The planned target `src/cash/drawers/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at pinned source line 751.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

These modules ingest evidence only. Authorization, observed capture, booked cash, clearing, settled funds, application and posting remain distinct. A mixed tender records each amount/source and explicit unknown or residual. No instrument issuance, external capture, debit, refund, transfer or remittance execution. Expose declared child interfaces: `cash_removal_binding.rs`, `cash_takings.rs`, `closing_count.rs`, `drawer_reconciliation.rs`, `drawer_reference.rs`, `opening_float_binding.rs`. Import is inert and cannot approve or move money.

A drawer’s observations must retain actor, drawer, and business cutoff; records after close never revise the closed snapshot in place.

# Integration

```text
qualified channel and owner observations
   ↓
cash / drawers module surface
   ↓
read-only tender and evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible cash / drawers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StageUnverified`, `TenderMismatch`, `SettlementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `TenderKind`, `OwnerRef`, `OriginalSourceRef`, `Amount`, `Currency`, `ValueDate`, `ProviderReceipt`, `Stage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Close drawer A on USD 20 and import a later USD 5 counted observation. A’s closed amount stays 20 and the new observation remains separately traceable.

Original acceptance context: Apply [N](../../../PAYMENTS-ACCEPTANCE-158.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
