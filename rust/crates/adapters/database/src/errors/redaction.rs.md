# Ownership

This file owns the planned `src/errors/redaction.rs` responsibility listed in the [Database design](../../DATABASE-DESIGN.md). Map nested causes to sanitized detail and refuse raw SQL, bound values, credentials or local paths in ordinary outputs.

No Rust source exists here at the verified baseline.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 3134; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Map nested causes to sanitized detail and refuse raw SQL, bound values, credentials or local paths in ordinary outputs. Evaluate the relevant `ErrorCode, OperationStage, EffectId, OutcomeDisposition, RetryClass` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Error view preserves typed category and exposed summary while omitting private payload details; withheld metadata is distinct from no error.

# Integration

```text
Provider failure and original effect stage
   ↓
Database adapter errors/redaction
   ↓
Safe caller-facing error or reconciliation direction
```

Preserve the legacy route until equivalence is verified. Do not fall back to another store or weaker semantics on insufficiency.

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `PreSubmitFailure, KnownAbort or UncertainCommit` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `ErrorCode, OperationStage, EffectId, OutcomeDisposition, RetryClass` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

File-specific proposed acceptance (NotRun): Synthetic error E includes public category and withheld context marker; show category, withheld context, no original payload.

Run [DB108-05](../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-05) and focused positive/negative checks for this rule: Map nested causes to sanitized detail and refuse raw SQL, bound values, credentials or local paths in ordinary outputs. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
