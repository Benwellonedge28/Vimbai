<!-- Observability / checkpoint metrics; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped checkpoint metrics administrative record or status rule. For checkpoint metrics, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states. Reading or changing local metadata is not permission to send, deliver, publish, or contact a provider.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. For checkpoint metrics, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
scoped evidence, definitions and versioned operational records
   ↓
Observability / checkpoint metrics
   ↓
Authorized internal review or read-only status consumer; source context: authorization-preserving diagnostics and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible checkpoint metrics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: For checkpoint metrics, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
