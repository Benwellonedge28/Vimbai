<!-- Verification / historical verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical verification contract for Reference Data `verification`. The planned target `src/verification/historical_verification.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 2285.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated here.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. For historical verification, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result. Staged data is not active evidence. Aliases do not replace owner identity or authoritative semantics.

# Integration

~~~text
sanitized dataset event and verified audience policy
   ↓
Verification / historical verification
   ↓
authorized observers and synthetic validation
~~~

# Scalability

No semantic limit is imposed on eligible historical verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For historical verification, preserve precise evidence ownership and scope, and sanitize observations. Lose the reply after the first recorded observation and retry only with its original ID; the result must not represent a new owner operation.
