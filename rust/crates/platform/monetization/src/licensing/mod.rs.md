<!-- Src Licensing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `licence.rs`, `licence_authority.rs`, `licence_claims.rs`, `renewal.rs`, `repository.rs`, `revocation.rs`, `verification.rs`. The pinned owner design declares `src/licensing/mod.rs` at line 1584.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Only the selected eligible Book and plan get trial access. Essential Personal USD3 has no trial; eligible seven-day trials use 168 elapsed hours from verified activation. Expiry cannot revoke authorized local record access or imply consent to charge. Expose the mapped local interfaces: `deployments/`, `issuance.rs`, `licence.rs`, `licence_authority.rs`, `licence_claims.rs`, `offline/`, `renewal.rs`, `repository.rs`, `revocation.rs`, `verification.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `licence.rs`, `licence_authority.rs`, `licence_claims.rs`, `renewal.rs`, `repository.rs`, `revocation.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
explicit user choice and verified commercial events
   ↓
Src Licensing interface composition
   ↓
scoped commercial entitlement projection
~~~

# Scalability

No semantic limit is imposed on eligible licensing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TrialIneligible`, `ActivationUnverified`, `EntitlementExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subscription_id`, `book_id`, `plan_edition`, `trial_activation`, `entitlement_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Personal USD3 rejects trial; an eligible USD5 user chooses 168-hour trial. Expiry withdraws premium access under policy but preserves authorized local data and does not create a charge without separate authorization. For this module, compare closure over `licence.rs`, `licence_authority.rs`, `licence_claims.rs`, `renewal.rs`, `repository.rs`, `revocation.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
