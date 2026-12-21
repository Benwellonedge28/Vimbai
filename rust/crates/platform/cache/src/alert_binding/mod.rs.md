# Ownership

This file owns the alert binding module surface contract for Cache `alert_binding`. The planned target `src/alert_binding/mod.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2598.

Exact planned placement: [pinned master](../../CACHE-DESIGN.md) at source line 2598; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. Expose the mapped local interfaces: `backend_failure_signal.rs`, `cache_pressure_signal.rs`, `coherence_failure_signal.rs`, `corruption_signal.rs`, `recovery_signal.rs`, `resource_exhaustion_signal.rs`. Importing the module performs no cache population, authoritative write or reference activation.

Reconciliation rule: Alert binding facade exposes six named signal categories as Cache observations, not Alerts resolutions or Notifications receipts. Direct child contracts: `backend_failure_signal.rs`, `cache_pressure_signal.rs`, `coherence_failure_signal.rs`, `corruption_signal.rs`, `recovery_signal.rs`, `resource_exhaustion_signal.rs`.

# Integration

```text
independently qualified semantic records and disclosure policy
   ↓
alert binding module surface
   ↓
scoped consumers and owner evidence lookup
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible alert binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic cache-pressure and recovery observations appear as two signal kinds; no alert resolution or notification delivery is reported.

Apply [C05](../../CACHE-ACCEPTANCE-170.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
