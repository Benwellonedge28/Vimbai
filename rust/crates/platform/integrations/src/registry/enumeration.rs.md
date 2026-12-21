# Ownership

This file owns the enumeration contract for Integrations `registry`. The planned target `src/registry/enumeration.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 518.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 518; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. For enumeration, record the registry fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Registry enumeration exposes stable record identity and edition without collapsing equally labeled entries.

# Integration

```text
approved provider registry and scoped consumer request
   ↓
enumeration
   ↓
integration qualification
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible enumeration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

## local-integrations-src-registry-enumeration

New local acceptance (NotRun): Read two fictional document connectors named Import with IDs C1 and C2; return both as distinct records.

Historical reference I01 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

Apply I01 (historical unresolved reference) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
