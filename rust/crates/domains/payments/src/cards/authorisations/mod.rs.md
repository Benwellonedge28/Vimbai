# Ownership

This file owns the cards / authorisations module surface contract for Payments `cards/authorisations`. The planned target `src/cards/authorisations/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 864.

Exact repository placement verified against [pinned master](../../../PAYMENTS-DESIGN.md) line 864 for `rust/crates/domains/payments/src/cards/authorisations/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

These modules ingest evidence only. Authorization, observed capture, booked cash, clearing, settled funds, application and posting remain distinct. A mixed tender records each amount/source and explicit unknown or residual. No instrument issuance, external capture, debit, refund, transfer or remittance execution. Expose declared child interfaces: `authorisation_evidence.rs`, `authorisation_expiry.rs`, `authorisation_reversal.rs`, `authorisation_status.rs`, `declined_authorisation.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: authorisation catalogue is an inert record reference surface, never initiates card operations or exposes instrument secrets; direct owner interfaces are exactly authorisation_evidence.rs, authorisation_status.rs, authorisation_expiry.rs, declined_authorisation.rs, authorisation_reversal.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `authorisation_evidence.rs.md`, `authorisation_expiry.rs.md`, `authorisation_reversal.rs.md`, `authorisation_status.rs.md`, `declined_authorisation.rs.md`.

# Integration

```text
qualified channel and owner observations
   ↓
cards / authorisations module surface
   ↓
read-only tender and evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible cards / authorisations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StageUnverified`, `TenderMismatch`, `SettlementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `TenderKind`, `OwnerRef`, `OriginalSourceRef`, `Amount`, `Currency`, `ValueDate`, `ProviderReceipt`, `Stage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic generic authorisation references share label but distinct original event IDs; return separate recorded outcomes without contacting a processor.

Case trace: [n](../../../PAYMENTS-ACCEPTANCE-158.md#n).

Apply [N](../../../PAYMENTS-ACCEPTANCE-158.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
