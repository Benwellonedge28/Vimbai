# Ownership

This file owns the authority revoked mid operation verification fixture for Api Server `tests/fault_injection`. The planned target `tests/fault_injection/authority_revoked_mid_operation.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 5171.

Exact planned placement: [pinned master](../../API-SERVER-DESIGN.md) at source line 5171; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Tests verify functional safety and ownership under synthetic conditions; no exploit cases, real destinations or live side effects. Testing records owned outcomes separately from HTTP responses. Use synthetic authority revoked mid operation fixtures, one owning service, exact scoped outcomes and durable effect count assertions; do not contact real recipients or targets.

Reconciliation rule: A synthetic owner response reporting revoked status cannot be represented as active authority or a successful pending effect; previously observed receipt is historical evidence only.

# Integration

```text
isolated synthetic fixture and pinned expected contract
   ↓
authority revoked mid operation
   ↓
repository verification and acceptance review
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible authority revoked mid operation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `BoundaryFailure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `scope_ref`, `expected_owner_outcome`, `run_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fake result has pending operation O and owner revocation observation; verify no newly claimed applied receipt and record pending versus revoked separately.

Apply [A07](../../API-SERVER-ACCEPTANCE-175.md#a07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
