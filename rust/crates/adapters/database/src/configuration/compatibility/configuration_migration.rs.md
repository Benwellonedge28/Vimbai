<!-- Adapters/Database configuration migration contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/configuration/compatibility/configuration_migration.rs` responsibility listed in the Database design. Translate legacy configuration once into explicit canonical fields; stage validation and report unresolved fields without applying defaults silently. No Rust source exists here at the verified baseline.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Translate legacy configuration once into explicit canonical fields; stage validation and report unresolved fields without applying defaults silently. Evaluate the relevant `Mode, ProviderId, ConfigurationRevision, PolicyRef, SecretRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Authorized environment and deployment configuration
   ↓
Adapters/Database configuration migration contract
   ↓
Accepted adapter selection or configuration report
~~~

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `MissingConfiguration, ConflictingSource or DowngradeRefused` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `Mode, ProviderId, ConfigurationRevision, PolicyRef, SecretRef` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

**Proposed; NotRun.** **Configuration / NotRun.** The hosted process has no PostgreSQL setting but an old Neo4j setting. Refuse hosted startup rather than write to Neo4j. Setting the PostgreSQL name alone does not pass the readiness check. Verify the configuration migration result tracks its own scoped evidence; an unavailable owner result stays unresolved.
