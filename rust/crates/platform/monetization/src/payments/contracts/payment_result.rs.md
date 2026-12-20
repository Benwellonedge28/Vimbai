<!-- Payment Result scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the payment result contract for Monetization `payments/contracts`. The pinned owner design declares `src/payments/contracts/payment_result.rs` at line 1407.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. For payment result, preserve exact amount, explicit currency, merchant reference and authorized edition. Evidence of confirmed provider fact, allocation and journal recording must remain separate.

# Integration

~~~text
subscription schedule and verified merchant evidence
   ↓
Payment Result scoped contract
   ↓
commercial reconciliation and independently owned merchant adapters
~~~

# Scalability

No semantic limit is imposed on eligible payment result work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `InvoiceMismatch`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `invoice_id`, `subscription_id`, `provider_event_id`, `amount_currency`, `settlement_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An invoice reports paid locally but provider proof is missing: show unresolved and do not activate premium. Exact repeat of qualified proof changes entitlement once; altered proof conflicts. File-specific observation to verify: For payment result, preserve exact amount, explicit currency, merchant reference and authorized edition. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
