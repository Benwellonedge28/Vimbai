<!-- Verification / snapshot verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the snapshot verification contract for Reference Data `verification`. The planned target `src/verification/snapshot_verification.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 2281.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated here.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. For snapshot verification, pin the original scope and checkpoint. Stage incomplete or incompatible data; restored derived copies do not establish authority, freshness or writer eligibility. Staged data is not active evidence. Aliases do not replace owner identity or authoritative semantics.

# Integration

~~~text
sanitized dataset event and verified audience policy
   ↓
Verification / snapshot verification
   ↓
authorized observers and synthetic validation
~~~

# Scalability

No semantic limit is imposed on eligible snapshot verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For snapshot verification, pin the original scope and checkpoint. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.
