<!-- Connection factory; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/postgres/connection_factory.rs` responsibility in the [Database design](../../../DATABASE-DESIGN.md). Create provider clients only inside authorized supervised execution boundary with accepted identity, deadline and secret reference. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/postgres/connection_factory.rs` at line 665.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Connection construction is scoped to provider instance and configuration revision, preserving prior factory entries when a proposed edit fails. Create provider clients only inside authorized supervised execution boundary with accepted identity, deadline and secret reference. Qualify the applicable `ProviderId, ConfigurationEpoch, SchemaGeneration, ExpectedRole` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Approved hosted PostgreSQL role and configuration
   ↓
Connection factory
   ↓
Qualified PostgreSQL binding or observation
~~~

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `WrongServer, SchemaMismatch or UnverifiedCapability` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `ProviderId, ConfigurationEpoch, SchemaGeneration, ExpectedRole`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

**Proposed; NotRun.** Archived integration scenario: Pg General  /  NotRun. A reachable PostgreSQL endpoint belongs to wrong store or has wrong schema epoch. Block all readiness requiring target identity even if connect succeeds. Isolated module check: Build a toy P1 connection descriptor, then stage an unsupported P2 descriptor. P1 remains independently available and P2 explicitly unqualified.
