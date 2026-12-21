<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `accounting_reference_recovery.rs`, `historical_document_snapshot.rs`, `legacy_customer.rs`, `legacy_discount_rule.rs`, `legacy_invoice.rs`, `legacy_invoice_line.rs`, `legacy_invoice_status.rs`, `legacy_monetary_value.rs`, `legacy_payment.rs`, `legacy_plan.rs`, `legacy_subscription.rs`, `legacy_tier_price.rs`, `migration_receipt.rs`, `migration_validation.rs`, `settlement_reconciliation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2178.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Owner evidence and current role remain distinct. Compatibility mapping preserves original invoice identifiers, exact amounts and receipts. Document appearance, extracted data or capability flags do not create credit ratings, business authority or financial effects. Expose declared child interfaces: `accounting_reference_recovery.rs`, `historical_document_snapshot.rs`, `legacy_customer.rs`, `legacy_discount_rule.rs`, `legacy_invoice.rs`, `legacy_invoice_line.rs`, `legacy_invoice_status.rs`, `legacy_monetary_value.rs`, `legacy_payment.rs`, `legacy_plan.rs`, `legacy_subscription.rs`, `legacy_tier_price.rs`, `migration_receipt.rs`, `migration_validation.rs`, `settlement_reconciliation.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `accounting_reference_recovery.rs`, `historical_document_snapshot.rs`, `legacy_customer.rs`, `legacy_discount_rule.rs`, `legacy_invoice.rs`, `legacy_invoice_line.rs`, `legacy_invoice_status.rs`, `legacy_monetary_value.rs`, `legacy_payment.rs`, `legacy_plan.rs`, `legacy_subscription.rs`, `legacy_tier_price.rs`, `migration_receipt.rs`, `migration_validation.rs`, `settlement_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified owner-domain records and approved scoped access
   ↓
Src Migration module boundary
   ↓
reporting, interoperability and cutover
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `MigrationBlocked`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SourceRevision`, `RecordRef`, `LegacyId`, `Currency`, `PermissionRef`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Migrate two equal-value invoice rows with different customer IDs; swapped evidence blocks cutover. Revoked users cannot reveal invoice metadata from cached results. In a synthetic composition fixture, import each previously qualified child (`accounting_reference_recovery.rs`, `historical_document_snapshot.rs`, `legacy_customer.rs`, `legacy_discount_rule.rs`, `legacy_invoice.rs`, `legacy_invoice_line.rs`, `legacy_invoice_status.rs`, `legacy_monetary_value.rs`, `legacy_payment.rs`, `legacy_plan.rs`, `legacy_subscription.rs`, `legacy_tier_price.rs`, `migration_receipt.rs`, `migration_validation.rs`, `settlement_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
