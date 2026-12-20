<!-- Physical backup binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/postgres/backup/physical_backup_binding.rs` responsibility in the [Database design](../../../../DATABASE-DESIGN.md). Bind server-controlled artifact, identity and recovery lineage as declared, verify independently and refuse unsupported restore combinations. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/postgres/backup/physical_backup_binding.rs` at line 758.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Physical backup metadata references its scoped provider and checkpoint without asserting writer activation. Bind server-controlled artifact, identity and recovery lineage as declared, verify independently and refuse unsupported restore combinations. Qualify the applicable `GenerationId, TimelineRef, Watermark, ArtifactRef, CapabilityEvidence` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Authorized backup/replica lineage and target evidence
   ↓
Physical backup binding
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

**Proposed; NotRun.** Archived integration scenario: **Pg Recovery  /  NotRun.** Keep a healthy replica from serving an older cut when current observed source evidence is mandatory. During isolated restore remove one required archive segment; qualification must stop before promotion. Isolated module check: Make a synthetic archive reference for provider P and cut C9; verify a conflicting observed C10 does not qualify that reference or activate a writer.
