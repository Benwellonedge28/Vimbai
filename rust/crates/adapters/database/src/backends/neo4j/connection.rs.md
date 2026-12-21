<!-- Connection; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/neo4j/connection.rs` responsibility in the [Database design](../../../DATABASE-DESIGN.md). Open nominated source with read-only workload intent and verify identity before reading a migration cut. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/neo4j/connection.rs` at line 819.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

A native backend connection observation is qualified for the configured instance only and cannot prove persistence of a requested record. Open nominated source with read-only workload intent and verify identity before reading a migration cut. Qualify the applicable `SourceGraphId, ReadCut, EdgeKey, MigrationRevision` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Authorized legacy graph extraction scope
   ↓
Connection
   ↓
Qualified legacy extraction and target validator
~~~

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `CutUnavailable, OrphanEndpoint or ProviderRoleDenied` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `SourceGraphId, ReadCut, EdgeKey, MigrationRevision`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

**Proposed; NotRun.** Archived integration scenario: Neo4J  /  NotRun. A legacy extract retains an edge whose endpoint was excluded. Mark export incomplete; do not drop the relationship or activate an otherwise count-matching target. Isolated module check: Mark toy connection object N1 healthy while record lookup has not completed. Show health and unresolved readback independently.
