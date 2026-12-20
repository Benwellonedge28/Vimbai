<!-- Transaction conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/errors/categories/transaction_conflict.rs` responsibility listed in the [Database design](../../../DATABASE-DESIGN.md). Classify known rollback/retry only when provider evidence supports it; continuation does not bypass current authorization. No Rust source exists here at the verified baseline. The pinned owner design declares `src/errors/categories/transaction_conflict.rs` at line 3142.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Conflict is an observed outcome tied to the original expected revision and is not interchangeable with missing response. Classify known rollback/retry only when provider evidence supports it; continuation does not bypass current authorization. Evaluate the relevant `ErrorCode, OperationStage, EffectId, OutcomeDisposition, RetryClass` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Provider failure and original effect stage
   ↓
Transaction conflict
   ↓
Safe caller-facing error or reconciliation direction
~~~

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

**Proposed; NotRun.** Archived integration scenario: Errors  /  NotRun. Force two timeouts: one before admission and one after simulated durable effect but before reply. The latter requires original-key lookup, not retry under a new key. Validate legacy NotFound route response for a foreign Book. Isolated module check: Return stale-version conflict for one toy record and a withheld reply after another accepted request; classify separately without labeling either completed.
