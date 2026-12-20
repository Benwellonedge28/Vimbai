<!-- Overrides / approval reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the approval reference contract for Reference Data `overrides`. The planned target `src/overrides/approval_reference.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1319.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated by this companion.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. For approval reference, link the overrides record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. This boundary returns scoped reference data or administrative evidence only; aliases do not replace owner identities or change meanings, and a staged edition is not active.

# Integration

~~~text
approved dataset change and current versioned governance decisions
   ↓
Overrides / approval reference
   ↓
publication and qualified reader admission
~~~

# Scalability

No semantic limit is imposed on eligible approval reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For approval reference, link the overrides record to its original source edition, scope and cutoff. The latter must retain prior qualified state and cannot grant authority.
