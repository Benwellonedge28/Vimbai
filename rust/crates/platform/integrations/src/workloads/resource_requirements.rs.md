# Ownership

This file owns the resource requirements contract for Integrations `workloads`. The planned target `src/workloads/resource_requirements.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2551.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2551; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. For resource requirements, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly.

Reconciliation rule: Resource requirement metadata identifies declared quantity and unit separately from observed allocation and business completion.

# Integration

```text
approved synthetic observations and closed fixture interfaces
   ↓
resource requirements
   ↓
integration verification and operators
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible resource requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional local import declared requirement 10 MiB with unknown allocation; show declared value and allocation unavailable.

Apply [I06](../../INTEGRATIONS-ACCEPTANCE-169.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
