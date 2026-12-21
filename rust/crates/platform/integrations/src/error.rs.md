# Ownership

This file owns the error contract for Integrations `src`. The planned target `src/error.rs` appears in the [pinned master](../INTEGRATIONS-DESIGN.md) at source line 320.

Exact planned placement: [pinned master](../INTEGRATIONS-DESIGN.md) at source line 320; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. For error, record the src fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: An integration error projection preserves affected request identity and observed issue together with separate outcome completeness state.

# Integration

```text
approved provider registry and scoped consumer request
   ↓
error
   ↓
integration qualification
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional import request I1 with unavailable source observation and no completed result; show issue and incomplete result rather than empty success.

Apply [I01](../INTEGRATIONS-ACCEPTANCE-169.md#i01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
