# Ownership

This file owns the planned `src/maintenance/mod.rs` responsibility listed in the [Database design](../../DATABASE-DESIGN.md). Expose planned, running, paused, verified and failed maintenance stages separately.

No Rust source exists here at the verified baseline.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 2975; design only, not implementation or execution evidence.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Expose planned, running, paused, verified and failed maintenance stages separately. Evaluate the relevant `MaintenanceId, IntentKind, ExpectedGeneration, BudgetRevision, CheckpointRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Distinguish recorded maintenance lifecycle observations from independently checked source-record completeness. Exact direct child contracts: `execution/mod.rs`, `integrity/mod.rs`, `maintenance_context.rs`, `maintenance_eligibility.rs`, `maintenance_operation.rs`, `maintenance_policy.rs`, `optimisation/mod.rs`.

# Integration

```text
Accepted maintenance policy and current substrate state
   ↓
Database adapter maintenance/mod
   ↓
Maintenance receipt or staged candidate
```

Preserve the legacy route until equivalence is verified. Do not fall back to another store or weaker semantics on insufficiency.

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `WindowDenied, PinPresent or VerificationIncomplete` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `MaintenanceId, IntentKind, ExpectedGeneration, BudgetRevision, CheckpointRef` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

File-specific proposed acceptance (NotRun): Job M6 is reported finished with a check missing for record C; expose finished observation alongside pending verification, not a verified dataset.

Run [DB108-06](../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-06) and focused positive/negative checks for this rule: Expose planned, running, paused, verified and failed maintenance stages separately. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
