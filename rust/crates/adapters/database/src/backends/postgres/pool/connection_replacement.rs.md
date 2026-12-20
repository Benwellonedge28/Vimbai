<!-- Connection replacement; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/postgres/pool/connection_replacement.rs` responsibility in the Database design. Replace unusable client only with a verified fresh client under the same approved provider identity and active lease budget. The pinned owner design declares `src/backends/postgres/pool/connection_replacement.rs` at line 675.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Replace unusable client only with a verified fresh client under the same approved provider identity and active lease budget. Qualify the applicable `LeaseId, ProviderEpoch, CapacityRevision, RequestStage` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Qualified bounded PostgreSQL admission
   ↓
Connection replacement
   ↓
Leased client or bounded wait outcome
~~~

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `StaleLease, CapacityUnavailable or Timeout` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `LeaseId, ProviderEpoch, CapacityRevision, RequestStage`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

**Proposed; NotRun.** Fixture expected outcome: With active capacity 2 and idle capacity 1, a third acquisition cannot open a new client before release. Drain old leases after an epoch change and never return a tainted client. Module assertion: After failure of one active client, do not make the old client reusable. Replacing it requires a fresh observed generation under the same approved active-lease budget.
