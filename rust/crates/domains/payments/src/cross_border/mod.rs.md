# Ownership

This file owns the cross border module surface contract for Payments `cross_border`. The planned target `src/cross_border/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1508.

Exact repository placement verified against [pinned master](../../PAYMENTS-DESIGN.md) line 1508 for `rust/crates/domains/payments/src/cross_border/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Expose declared child interfaces: `beneficiary_institution_binding.rs`, `correspondent_payment_evidence.rs`, `cross_border_reconciliation.rs`, `cross_border_reference.rs`, `destination_jurisdiction.rs`, `intermediary_fee_binding.rs`, `intermediary_institution_binding.rs`, `originating_institution_binding.rs`, `originating_jurisdiction.rs`, `regulatory_evidence_binding.rs`, `remittance_evidence.rs`, `settlement_delay.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: cross-border record catalogue preserves originating and destination scope/currency as evidence metadata, not a transfer operation; direct owner interfaces are exactly cross_border_reference.rs, originating_jurisdiction.rs, destination_jurisdiction.rs, originating_institution_binding.rs, intermediary_institution_binding.rs, beneficiary_institution_binding.rs, remittance_evidence.rs, correspondent_payment_evidence.rs, intermediary_fee_binding.rs, settlement_delay.rs, regulatory_evidence_binding.rs, cross_border_reconciliation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `beneficiary_institution_binding.rs.md`, `correspondent_payment_evidence.rs.md`, `cross_border_reconciliation.rs.md`, `cross_border_reference.rs.md`, `destination_jurisdiction.rs.md`, `intermediary_fee_binding.rs.md`, `intermediary_institution_binding.rs.md`, `originating_institution_binding.rs.md`, `originating_jurisdiction.rs.md`, `regulatory_evidence_binding.rs.md`, `remittance_evidence.rs.md`, `settlement_delay.rs.md`.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
cross border module surface
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible cross border module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IntakeIncomplete`, `UnknownCurrency`, `SourceConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `SourceRowId`, `ScopedProviderRef`, `ExactAmount`, `Currency`, `RateRef`, `ObservedAt`, `SourceEvidence`, `ReviewStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture transfer observation and separate approval record have different operation IDs; reader exposes unmatched references and never moves money.

Case trace: [m](../../PAYMENTS-ACCEPTANCE-158.md#m).

Apply [M](../../PAYMENTS-ACCEPTANCE-158.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
