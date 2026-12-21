# Ownership

This file owns the upgrade contract for Integrations `connectors/lifecycle`. The planned target `src/connectors/lifecycle/upgrade.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 596.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 596; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. For upgrade, record the connectors / lifecycle fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Upgrade history retains previous connector edition and new proposal while leaving prior import records linked to original edition.

# Integration

```text
approved provider registry and scoped consumer request
   ↓
upgrade
   ↓
integration qualification
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible upgrade work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic import R1 created under edition 1 and proposed upgrade to 2; keep R1 source edition 1.

Apply [I01](../../../INTEGRATIONS-ACCEPTANCE-169.md#i01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
