# Ownership

This file owns the stale resolution contract for Capabilities `concurrency`. The planned target `src/concurrency/stale_resolution.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1837.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Record exact scope and original IDs across retry; logs do not expose credentials, private data or unrestricted user-provided execution. Runtime race cannot promote stale decisions. For stale resolution, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness.

A resolution snapshot that predates a newly published catalogue revision must carry stale status explicitly.

# Integration

```text
scoped decision snapshot and synthetic verification records
   ↓
stale resolution
   ↓
reconciliation, diagnostics and acceptance review
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible stale resolution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `IdentityConflict`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `policy_revision`, `source_cursor`, `redacted_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Capability label changes in edition 3 while reading edition 2; current lookup returns edition 3 or explicit stale edition 2, not an unlabeled old result.

Apply [C07](../../CAPABILITIES-ACCEPTANCE-168.md#c07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
