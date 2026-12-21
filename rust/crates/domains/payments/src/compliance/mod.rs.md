# Ownership

This file owns the compliance module surface contract for Payments `compliance`. The planned target `src/compliance/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 2159.

Exact repository placement verified against [pinned master](../../PAYMENTS-DESIGN.md) line 2159 for `rust/crates/domains/payments/src/compliance/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Protect private account data; no disclosure after revocation. Signals are not accusations, authorization, settlement, matching or execution. Legacy labels remain attributed to legacy behavior; unknown, skipped and exact zero are separate. Expose declared child interfaces: `card_data_requirement_binding.rs`, `compliance_evidence.rs`, `cross_border_requirement_binding.rs`, `financial_crime_policy_binding.rs`, `merchant_requirement_binding.rs`, `payment_jurisdiction_binding.rs`, `payment_method_requirement.rs`, `provider_eligibility_binding.rs`, `record_retention_binding.rs`, `sanctions_screening_binding.rs`, `transaction_reporting_binding.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Compliance metadata facade retains supplied external requirement and review reference records with exact edition and opaque scoped identity; it does not determine eligibility, perform screening, contact a provider, submit reports or grant approval. Exact direct owner interfaces: payment_jurisdiction_binding.rs, payment_method_requirement.rs, provider_eligibility_binding.rs, merchant_requirement_binding.rs, transaction_reporting_binding.rs, cross_border_requirement_binding.rs, sanctions_screening_binding.rs, financial_crime_policy_binding.rs, card_data_requirement_binding.rs, record_retention_binding.rs, compliance_evidence.rs.

Exact direct planned child contracts: `card_data_requirement_binding.rs.md`, `compliance_evidence.rs.md`, `cross_border_requirement_binding.rs.md`, `financial_crime_policy_binding.rs.md`, `merchant_requirement_binding.rs.md`, `payment_jurisdiction_binding.rs.md`, `payment_method_requirement.rs.md`, `provider_eligibility_binding.rs.md`, `record_retention_binding.rs.md`, `sanctions_screening_binding.rs.md`, `transaction_reporting_binding.rs.md`.

# Integration

```text
enforced scope and qualified observed payment history
   ↓
compliance module surface
   ↓
authorized analytics, projections and compatibility review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible compliance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeDenied`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `GrantRef`, `PolicyEdition`, `Snapshot`, `Coverage`, `ObservedState`, `LegacyRef`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock payment-method requirement descriptor and external reporting descriptor share label but record separate source IDs, one with missing review pointer and one with recorded pointer. Reader preserves the two metadata records without provider interaction or filing.

Case trace: [u](../../PAYMENTS-ACCEPTANCE-158.md#u).

Apply [U](../../PAYMENTS-ACCEPTANCE-158.md#u) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
