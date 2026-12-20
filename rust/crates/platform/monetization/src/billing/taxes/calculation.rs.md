<!-- Calculation; planned design only, no implementation claimed. -->

# Ownership

This file owns the calculation contract for Monetization `billing/taxes`. The pinned owner design declares `src/billing/taxes/calculation.rs` at line 1372.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. For calculation, pin the billing / taxes record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

# Integration

~~~text
subscription schedule and verified merchant evidence
   ↓
Calculation
   ↓
commercial reconciliation and independently owned merchant adapters
~~~

# Scalability

No semantic limit is imposed on eligible calculation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `InvoiceMismatch`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `invoice_id`, `subscription_id`, `provider_event_id`, `amount_currency`, `settlement_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An invoice reports paid locally but provider proof is missing: show unresolved and do not activate premium. Exact repeat of qualified proof changes entitlement once; altered proof conflicts. File-specific assertion: Invoice creation, payment confirmation and entitlement activation are separate. Use synthetic typed records only; verify no owner mutation is inferred from this result.
