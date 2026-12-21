<!-- Licensing / commercial restrictions; planned design only, no implementation claimed. -->

# Ownership

This file owns the commercial restrictions contract for Reference Data `licensing`. The planned target `src/licensing/commercial_restrictions.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1005.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated here.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. For commercial restrictions, link the licensing record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. Staged data is not active evidence. Aliases do not replace owner identity or authoritative semantics.

# Integration

~~~text
approved dataset change and current versioned governance decisions
   ↓
Licensing / commercial restrictions
   ↓
publication and qualified reader admission
~~~

# Scalability

No semantic limit is imposed on eligible commercial restrictions work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For commercial restrictions, link the licensing record to its original source edition, scope and cutoff. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.
