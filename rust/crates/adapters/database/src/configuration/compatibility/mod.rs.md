# Ownership

This file owns the planned `src/configuration/compatibility/mod.rs` responsibility listed in the [Database design](../../../DATABASE-DESIGN.md). Support old configuration forms through a versioned adapter; no duplicate backend-selection authority during migration.

No Rust source exists here at the verified baseline.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 913; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Support old configuration forms through a versioned adapter; no duplicate backend-selection authority during migration. Evaluate the relevant `Mode, ProviderId, ConfigurationRevision, PolicyRef, SecretRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Configuration compatibility observation preserves exact configuration revision and targeted backend profile, not proof of runtime outcome. Direct child contracts: `configuration_migration.rs`, `legacy_environment.rs`.

# Integration

```text
Authorized environment and deployment configuration
   ↓
Database adapter configuration/compatibility/mod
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

File-specific proposed acceptance (NotRun): Synthetic config C1 was validated, current selection C2; show prior evidence out of scope and current NotRun.

Run [DB108-02](../../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-02) and focused positive/negative checks for this rule: Support old configuration forms through a versioned adapter; no duplicate backend-selection authority during migration. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
