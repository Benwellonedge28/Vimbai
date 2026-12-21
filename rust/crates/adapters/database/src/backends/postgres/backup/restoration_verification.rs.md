<!-- Restoration verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/postgres/backup/restoration_verification.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Reopen recovered PostgreSQL generation and compare manifest, schema, original effect IDs and content before authorized publication. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/postgres/backup/restoration_verification.rs` at line 761.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Restoration verification checks independent reproduction of records and schema at the intended cut, not a successful process exit. Reopen recovered PostgreSQL generation and compare manifest, schema, original effect IDs and content before authorized publication. Qualify the applicable `GenerationId, TimelineRef, Watermark, ArtifactRef, CapabilityEvidence` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Authorized backup/replica lineage and target evidence
   ↓
Restoration verification
   ↓
Isolated recovery or verified authorized read cut
~~~

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `IncompleteLineage, UnsafeTarget or CutUnavailable` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `GenerationId, TimelineRef, Watermark, ArtifactRef, CapabilityEvidence`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

**Proposed; NotRun.** Archived integration scenario: **Pg Recovery  /  NotRun.** Keep a healthy replica from serving an older cut when current observed source evidence is mandatory. During isolated restore remove one required archive segment; qualification must stop before promotion. Isolated module check: A simulated restore exits successfully but includes row B from a later cut; verification refuses the result and keeps the original evidence.
