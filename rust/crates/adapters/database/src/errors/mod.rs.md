# Ownership

This file owns the planned `src/errors/mod.rs` responsibility listed in the [Database design](../../DATABASE-DESIGN.md). Expose typed store errors and safe legacy mappings, preserving distinct outcome uncertainty.

No Rust source exists here at the verified baseline.

[lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/lib.rs) keeps NotFound for missing or cross-Book records, and distinguishes BadRequest from Invalid. [postgres.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/postgres.rs) maps provider causes into Graph detail; require sanitized calibrated disposition at the new boundary without changing existing route mappings silently.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 3128; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Expose typed store errors and safe legacy mappings, preserving distinct outcome uncertainty. Evaluate the relevant `ErrorCode, OperationStage, EffectId, OutcomeDisposition, RetryClass` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Errors facade preserves category, operation reference and independently observed effect grade, with no success inferred from silence. Direct child contracts: `backend_mapping/mod.rs`, `categories/mod.rs`, `error_classification.rs`, `error_code.rs`, `error_context.rs`, `redaction.rs`, `retryability.rs`, `store_error.rs`.

# Integration

```text
Provider failure and original effect stage
   ↓
Database adapter errors/mod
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

File-specific proposed acceptance (NotRun): Fake two errors share label but one has known refusal and another unknown effect; return distinct grades.

Run [DB108-05](../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-05) and focused positive/negative checks for this rule: Expose typed store errors and safe legacy mappings, preserving distinct outcome uncertainty. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
