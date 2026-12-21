<!-- Src Payments Verification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `payment_status.rs`, `reconciliation.rs`. The pinned owner design declares `src/payments/verification/mod.rs` at line 1420.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. Expose the mapped local interfaces: `payment_status.rs`, `reconciliation.rs`, `verification.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `payment_status.rs`, `reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
subscription schedule and verified merchant evidence
   ↓
Src Payments Verification interface composition
   ↓
commercial reconciliation and independently owned merchant adapters
~~~

# Scalability

No semantic limit is imposed on eligible payments / verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `InvoiceMismatch`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `invoice_id`, `subscription_id`, `provider_event_id`, `amount_currency`, `settlement_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An invoice reports paid locally but provider proof is missing: show unresolved and do not activate premium. Exact repeat of qualified proof changes entitlement once; altered proof conflicts. For this module, compare closure over `payment_status.rs`, `reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
