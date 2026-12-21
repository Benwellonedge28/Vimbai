<!-- Primary reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/postgres/replication_binding/primary_reference.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Bind current writer role to admitted provider, timeline and generation; role text alone is not authority. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/postgres/replication_binding/primary_reference.rs` at line 740.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Primary reference is an owner-scoped instance/epoch observation; listing the replica does not establish a new writable primary. Bind current writer role to admitted provider, timeline and generation; role text alone is not authority. Qualify the applicable `GenerationId, TimelineRef, Watermark, ArtifactRef, CapabilityEvidence` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Authorized backup/replica lineage and target evidence
   ↓
Primary reference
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

**Proposed; NotRun.** Archived integration scenario: Pg Recovery  /  NotRun. Keep a healthy replica from serving an older cut when current observed source evidence is mandatory. During isolated restore remove one required archive segment; qualification must stop before promotion. Isolated module check: A fixture lists former primary P1 and current active P2. Retain both observed references and keep P1 historical after restart.
