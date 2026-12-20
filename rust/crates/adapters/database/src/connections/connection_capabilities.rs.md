<!-- Connection capabilities; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/connections/connection_capabilities.rs` responsibility listed in the Database design. Qualify capabilities for negotiated server/driver and observed role; inherited pool settings are not evidence of permission. The pinned owner design declares `src/connections/connection_capabilities.rs` at line 2905.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Qualify capabilities for negotiated server/driver and observed role; inherited pool settings are not evidence of permission. Evaluate the relevant `ProviderId, ConnectionEpoch, LeaseId, RequestedRole, OperationRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Verified selection and storage request
   ↓
Connection capabilities
   ↓
Connection lease or safe disposition
~~~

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

**Proposed; NotRun.** Fixture expected outcome: Admit two leases under quota 2; a third waits or is denied as configured before opening a new active lease. Cancellation releases its slot once; a failed query connection is not reused. Rotate epoch; previously idle clients cannot serve new work. Module assertion: The reachable returned connection must have observed current role and server capabilities before reuse; simply using the existing pool is not proof.
