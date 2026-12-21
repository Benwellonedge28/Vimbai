# Ownership

This file owns the reconcile external operation contract for Integrations `examples`. The planned target `examples/reconcile_external_operation.rs` appears in the [pinned master](../INTEGRATIONS-DESIGN.md) at source line 2970.

Exact planned placement: [pinned master](../INTEGRATIONS-DESIGN.md) at source line 2970; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. Use isolated synthetic reconcile external operation fixtures. Assert scoped results and no unintended deliveries or writes. Lack of a provider fixture is NotRun.

Reconciliation rule: Reconciliation example checks original operation identity and separately reported owner result metadata, with absent outcome explicitly unresolved and no retransmission.

# Integration

```text
approved synthetic observations and closed fixture interfaces
   ↓
reconcile external operation
   ↓
integration verification and operators
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible reconcile external operation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock Q1 request and lost reply, owner result reference absent. Display Q1 unresolved, no duplicate request or actual call.

Apply [I06](../INTEGRATIONS-ACCEPTANCE-169.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
