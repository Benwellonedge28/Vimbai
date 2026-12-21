<!-- Stewardship / resolution evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the resolution evidence contract for Reference Data `stewardship`. The planned target `src/stewardship/resolution_evidence.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1282.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected or external action runs here.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. For resolution evidence, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result. Only an edition qualified for the requested owner, scope and cutoff can be used; an alias, staged package or display label cannot replace it.

# Integration

~~~text
approved dataset change and current versioned governance decisions
   ↓
Stewardship / resolution evidence
   ↓
publication and qualified reader admission
~~~

# Scalability

No semantic limit is imposed on eligible resolution evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for resolution evidence, preserve precise evidence ownership and scope, and sanitize observations. Remove one independently qualifying reference; verify a typed unavailable, incomplete, or unknown result instead of promoting readiness.
