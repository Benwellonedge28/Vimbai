<!-- Licensing / renewal package; planned design only, no implementation claimed. -->

# Ownership

This file owns the renewal package contract for Monetization `licensing/offline`. The planned target `src/licensing/offline/renewal_package.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1604.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Only the selected eligible Book and plan get trial access. Essential Personal USD3 has no trial; eligible seven-day trials use 168 elapsed hours from verified activation. Expiry cannot revoke authorized local record access or imply consent to charge. For renewal package, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
explicit user choice and verified commercial events
   ↓
Licensing / renewal package
   ↓
scoped commercial entitlement projection
~~~

# Scalability

No semantic limit is imposed on eligible renewal package work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TrialIneligible`, `ActivationUnverified`, `EntitlementExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subscription_id`, `book_id`, `plan_edition`, `trial_activation`, `entitlement_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/licensing/offline/renewal_package.rs, use an isolated fixture for this contract: For renewal package, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
