# Ownership

This file owns the application dispatch contract for Api Server `benches`. The planned target `benches/application_dispatch.rs` appears in the [pinned master](../API-SERVER-DESIGN.md) at pinned source line 5219.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Tests verify functional safety and ownership under synthetic conditions; no exploit cases, real destinations or live side effects. Testing records owned outcomes separately from HTTP responses. Use synthetic application dispatch fixtures, one owning service, exact scoped outcomes and durable effect count assertions; do not contact real recipients or targets.

Dispatch benchmark retains original input and handler identity and distinguishes dispatch return from owner commit.

# Integration

```text
isolated synthetic fixture and pinned expected contract
   ↓
application dispatch
   ↓
repository verification and acceptance review
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible application dispatch work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `BoundaryFailure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `scope_ref`, `expected_owner_outcome`, `run_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Dispatch the same draft intent D at pinned route and compare exact request/effect count. Drop fake owner reply; read same receipt by D instead of invoking the handler twice. Record as NotRun until the isolated benchmark runs.

Shared acceptance context: Apply [A07](../API-SERVER-ACCEPTANCE-175.md#a07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
