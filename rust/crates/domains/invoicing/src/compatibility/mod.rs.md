<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_billing_exports.rs`, `legacy_customer_commands.rs`, `legacy_discount_exports.rs`, `legacy_invoice_commands.rs`, `legacy_invoice_exports.rs`, `legacy_payment_commands.rs`, `legacy_service_routes.rs`, `legacy_subscription_commands.rs`, `legacy_wire_responses.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 2202.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Owner evidence and current role remain distinct. Compatibility mapping preserves original invoice identifiers, exact amounts and receipts. Document appearance, extracted data or capability flags do not create credit ratings, business authority or financial effects. Expose declared child interfaces: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_billing_exports.rs`, `legacy_customer_commands.rs`, `legacy_discount_exports.rs`, `legacy_invoice_commands.rs`, `legacy_invoice_exports.rs`, `legacy_payment_commands.rs`, `legacy_service_routes.rs`, `legacy_subscription_commands.rs`, `legacy_wire_responses.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_billing_exports.rs`, `legacy_customer_commands.rs`, `legacy_discount_exports.rs`, `legacy_invoice_commands.rs`, `legacy_invoice_exports.rs`, `legacy_payment_commands.rs`, `legacy_service_routes.rs`, `legacy_subscription_commands.rs`, `legacy_wire_responses.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified owner-domain records and approved scoped access
   ↓
Src Compatibility interface composition
   ↓
reporting, interoperability and cutover
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `MigrationBlocked`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SourceRevision`, `RecordRef`, `LegacyId`, `Currency`, `PermissionRef`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Migrate two equal-value invoice rows with different customer IDs; swapped evidence blocks cutover. Revoked users cannot reveal invoice metadata from cached results. For this module, compare closure over `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_billing_exports.rs`, `legacy_customer_commands.rs`, `legacy_discount_exports.rs`, `legacy_invoice_commands.rs`, `legacy_invoice_exports.rs`, `legacy_payment_commands.rs`, `legacy_service_routes.rs`, `legacy_subscription_commands.rs`, `legacy_wire_responses.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
