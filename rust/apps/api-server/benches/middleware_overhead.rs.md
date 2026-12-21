# Ownership

This file owns the middleware overhead contract for Api Server `benches`. The planned target `benches/middleware_overhead.rs` appears in the [pinned master](../API-SERVER-DESIGN.md) at pinned source line 5215.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Tests verify functional safety and ownership under synthetic conditions; no exploit cases, real destinations or live side effects. Testing records owned outcomes separately from HTTP responses. Use synthetic middleware overhead fixtures, one owning service, exact scoped outcomes and durable effect count assertions; do not contact real recipients or targets.

Overhead comparison uses identical route and fixture inputs and does not count middleware completion as underlying business application.

# Integration

```text
isolated synthetic fixture and pinned expected contract
   ↓
middleware overhead
   ↓
repository verification and acceptance review
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible middleware overhead work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `BoundaryFailure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `scope_ref`, `expected_owner_outcome`, `run_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Run equivalent in-process draft requests with the designated middleware and a harness control, compare semantic outputs and one effect; lose the fake reply and require scoped readback to preserve the original receipt. Record as NotRun until the isolated benchmark runs.

Shared acceptance context: Apply [A07](../API-SERVER-ACCEPTANCE-175.md#a07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
