<!-- Src Billing Invoices composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src billing invoices module surface and declared child composition, including `line_item.rs`, `receipt.rs`. The pinned owner design declares `src/billing/invoices/mod.rs` at line 1359.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. Expose the mapped local interfaces: `correction.rs`, `credit_note.rs`, `generation.rs`, `invoice.rs`, `issuance.rs`, `line_item.rs`, `numbering.rs`, `receipt.rs`. Importing has no payment, authority, activation or execution side effects. Keep the previously verified interfaces `line_item.rs`, `receipt.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
subscription schedule and verified merchant evidence
   ↓
Src Billing Invoices composition boundary
   ↓
commercial reconciliation and independently owned merchant adapters
~~~

# Scalability

No semantic limit is imposed on eligible billing / invoices module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `InvoiceMismatch`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `invoice_id`, `subscription_id`, `provider_event_id`, `amount_currency`, `settlement_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An invoice reports paid locally but provider proof is missing: show unresolved and do not activate premium. Exact repeat of qualified proof changes entitlement once; altered proof conflicts. Exercise the composition with the verified neighboring interfaces `line_item.rs`, `receipt.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
