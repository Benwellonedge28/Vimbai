<!-- Reference-Data impact assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns the impact assessment contract for Reference Data `activation`. The planned target `src/activation/impact_assessment.rs` appears in the pinned master at source line 1418.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. For impact assessment, link the activation record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
approved dataset change and current versioned governance decisions
   ↓
Reference-Data impact assessment
   ↓
publication and qualified reader admission
~~~

# Scalability

No semantic limit is imposed on eligible impact assessment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A verified package allows local use but not export. Do not publish its contents, even when an operator can see registry metadata. Separately verify this impact assessment read model reports unavailable rather than making an unqualified owner result appear complete.
