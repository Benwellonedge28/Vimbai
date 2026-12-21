<!-- Adapters/Database connection admission contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/resources/connections/connection_admission.rs` responsibility listed in the Database design. Admit only within configured role-specific capacity and lease deadlines; cancellation must release waiting budget once. No Rust source exists here at the verified baseline. postgres.rs checks pool capacity when returning a successful client. Connection admission is a distinct proposed control and must not remove native scoped worker execution or change financial isolation.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Admit only within configured role-specific capacity and lease deadlines; cancellation must release waiting budget once. Evaluate the relevant `BudgetRevision, WorkloadClass, ScopedLeaseId, UnitCount, ResourceState` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Scoped request and resource budget generation
   ↓
Adapters/Database connection admission contract
   ↓
Bounded work admission or resumable backpressure
~~~

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `CapacityUnavailable, LeaseExpired or Incomplete` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `BudgetRevision, WorkloadClass, ScopedLeaseId, UnitCount, ResourceState` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

**Proposed; NotRun.** **Resources / NotRun.** An atomic write needs nine units but only eight are available. Refuse the whole write. A paged read at quota yields a tied continuation and incomplete status; neither result masquerades as completed. Verify the connection admission result tracks its own scoped evidence; an unavailable owner result stays unresolved.
