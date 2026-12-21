# Ownership

This file owns the planned `src/configuration/mod.rs` responsibility listed in the [Database design](../../DATABASE-DESIGN.md). Load, reconcile and validate candidate configuration before activation under an explicit accepted epoch.

No Rust source exists here at the verified baseline.

[choose.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/choose.rs) names PostgreSQL only when VIMBAI_POSTGRES_URL is present. The kind helper reports the nominated provider without opening it. Preserve the existing lack of an implicit hosted fallback.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 884; design only, not implementation or execution evidence.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Load, reconcile and validate candidate configuration before activation under an explicit accepted epoch. Evaluate the relevant `Mode, ProviderId, ConfigurationRevision, PolicyRef, SecretRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Candidate configuration and active configuration have independently named epochs; pending validation cannot overwrite accepted provider selection. Exact direct child contracts: `compatibility/mod.rs`, `configuration_revision.rs`, `configuration_schema.rs`, `configuration_validation.rs`, `database_configuration.rs`, `policies/mod.rs`, `selection/mod.rs`, `sources/mod.rs`.

# Integration

```text
Authorized environment and deployment configuration
   ↓
Database adapter configuration/mod
   ↓
Accepted adapter selection or configuration report
```

Preserve the legacy route until equivalence is verified. Do not fall back to another store or weaker semantics on insufficiency.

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

File-specific proposed acceptance (NotRun): Active epoch E7 references provider A, candidate E8 B is invalid; return rejected E8 and active E7 unchanged.

Run [DB108-02](../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-02) and focused positive/negative checks for this rule: Load, reconcile and validate candidate configuration before activation under an explicit accepted epoch. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
