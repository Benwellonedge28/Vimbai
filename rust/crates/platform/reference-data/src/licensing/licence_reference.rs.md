<!-- Licensing / licence reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the licence reference contract for Reference Data `licensing`. The planned target `src/licensing/licence_reference.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 998.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated here.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. For licence reference, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use. Staged data is not active evidence. Aliases do not replace owner identity or authoritative semantics.

# Integration

~~~text
approved dataset change and current versioned governance decisions
   ↓
Licensing / licence reference
   ↓
publication and qualified reader admission
~~~

# Scalability

No semantic limit is imposed on eligible licence reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For licence reference, require current scoped policy and audience references. Repeat the valid fixture with the same display label but a revoked or unrelated scope; neither existence nor private metadata may leak.
