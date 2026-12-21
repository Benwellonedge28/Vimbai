<!-- Database configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/neo4j/configuration.rs` responsibility in the Database design. Use explicit authorized legacy source config separate from active hosted provider selection; only migration role permitted in deployment. No Rust source exists at this planned path in the verified revision.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Use explicit authorized legacy source config separate from active hosted provider selection; only migration role permitted in deployment. Qualify the applicable `SourceGraphId, ReadCut, EdgeKey, MigrationRevision` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Authorized legacy graph extraction scope
   ↓
Database configuration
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

**Proposed; NotRun.** **Neo4J / NotRun.** A legacy extract retains an edge whose endpoint was excluded. Mark export incomplete; do not drop the relationship or activate an otherwise count-matching target. Separately verify this configuration read model reports unavailable rather than making an unqualified owner result appear complete.
