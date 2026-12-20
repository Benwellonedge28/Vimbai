<!-- Adapters/Database resource diagnostics contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/diagnostics/resource_diagnostics.rs` responsibility listed in the Database design. Separate installed, permitted, reserved and used capacity under current policy; explain backpressure without declaring storage loss. No Rust source exists here at the verified baseline.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners; no external dispatch, authorization, device or network action, or financial effect.

# Invariants

Separate installed, permitted, reserved and used capacity under current policy; explain backpressure without declaring storage loss. Evaluate the relevant `DiagnosticClass, SafeOperationRef, EvidenceCut, BackendClass, ObservationState` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Approved observation and storage outcome
   ↓
Adapters/Database resource diagnostics contract
   ↓
Authorized diagnostic result
~~~

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `RedactionRequired, StaleObservation or UnknownOutcome` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `DiagnosticClass, SafeOperationRef, EvidenceCut, BackendClass, ObservationState` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

**Proposed; NotRun.** **Diagnostics / NotRun.** Inject a synthetic sentinel in a provider error and a nested connection URL. Confirm safe reports keep the error classification and operation reference but never disclose the sentinel or URL. Verify the resource diagnostics result tracks its own scoped evidence; an unavailable owner result stays unresolved.
