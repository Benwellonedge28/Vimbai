# Ownership

This file owns the deprecation contract for Integrations `providers/compatibility`. The planned target `src/providers/compatibility/deprecation.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 569.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 569; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. For deprecation, record the providers / compatibility fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Provider-specific deprecation metadata identifies the explicitly named edition and retains existing record references.

# Integration

```text
approved provider registry and scoped consumer request
   ↓
deprecation
   ↓
integration qualification
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible deprecation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

## local-integrations-src-providers-compatibility-deprecation

New local acceptance (NotRun): Read fictional provider P edition 2 marked deprecated, while historical import D references 1; preserve D edition 1.

Historical reference I01 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

Apply I01 (historical unresolved reference) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
