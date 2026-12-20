<!-- Entitlement Status; planned design only, no implementation claimed. -->

# Ownership

This file owns the entitlement status contract for Monetization `subscriptions/state`. The planned target `src/subscriptions/state/entitlement_status.rs` is declared in its pinned owner design, line 1167.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Only the selected eligible Book and plan get trial access. Essential Personal USD3 has no trial; eligible seven-day trials use 168 elapsed hours from verified activation. Expiry cannot revoke authorized local record access or imply consent to charge. For entitlement status, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records.

# Integration

~~~text
explicit user choice and verified commercial events
   ↓
Entitlement Status
   ↓
scoped commercial entitlement projection
~~~

# Scalability

No semantic limit is imposed on eligible entitlement status work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TrialIneligible`, `ActivationUnverified`, `EntitlementExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subscription_id`, `book_id`, `plan_edition`, `trial_activation`, `entitlement_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Personal USD3 rejects trial; an eligible USD5 user chooses 168-hour trial. Expiry withdraws premium access under policy but preserves authorized local data and does not create a charge without separate authorization. In the entitlement status projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
