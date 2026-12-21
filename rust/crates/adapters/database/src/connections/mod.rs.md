# Ownership

This file owns the planned `src/connections/mod.rs` responsibility listed in the [Database design](../../DATABASE-DESIGN.md). Expose connection leases and verified lifecycle status without deciding business permission or auto-retrying writes.

No Rust source exists here at the verified baseline.

[postgres.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/postgres.rs) opens a replacement client when it has no usable warm client, and keeps successful returned clients below the configured idle vector capacity. That comparison is not an admission bound on concurrently checked-out connections.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 2902; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Expose connection leases and verified lifecycle status without deciding business permission or auto-retrying writes. Evaluate the relevant `ProviderId, ConnectionEpoch, LeaseId, RequestedRole, OperationRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Connection states report pending, ready and unavailable distinctly, independently of data operations. Direct child contracts: `connection_cancellation.rs`, `connection_capabilities.rs`, `connection_configuration.rs`, `connection_health.rs`, `connection_identity.rs`, `connection_lifecycle.rs`, `connection_metrics.rs`, `connection_recovery.rs`, `connection_timeout.rs`, `connection_validation.rs`, `connection_verification.rs`.

# Integration

```text
Verified selection and storage request
   ↓
Database adapter connections/mod
   ↓
Connection lease or safe disposition
```

Preserve the legacy route until equivalence is verified. Do not fall back to another store or weaker semantics on insufficiency.

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `StaleLease, ConnectionUnavailable or OutcomeUnknown` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `ProviderId, ConnectionEpoch, LeaseId, RequestedRole, OperationRef` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

File-specific proposed acceptance (NotRun): A descriptor exists for connection C1 without ready observation; expect pending, no ready state.

Run [DB108-03](../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-03) and focused positive/negative checks for this rule: Expose connection leases and verified lifecycle status without deciding business permission or auto-retrying writes. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
