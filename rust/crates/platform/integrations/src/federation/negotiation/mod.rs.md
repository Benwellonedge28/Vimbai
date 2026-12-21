# Ownership

This file owns the federation / negotiation module surface contract for Integrations `federation/negotiation`. The planned target `src/federation/negotiation/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1942.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1942; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Exchange only explicitly permitted data to approved destinations, under current scope. Do not accept arbitrary commands or treat provider messages as instructions. Expose the mapped local interfaces: `capability_exchange.rs`, `interoperability_contract.rs`, `protocol_negotiation.rs`, `schema_negotiation.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Negotiation facade keeps capability declaration, protocol edition, schema edition and interoperability evidence as distinct descriptors. Direct child contracts: `capability_exchange.rs`, `interoperability_contract.rs`, `protocol_negotiation.rs`, `schema_negotiation.rs`.

# Integration

```text
approved provider binding and current Book policy
   ↓
federation / negotiation module surface
   ↓
safe data admission and redacted telemetry
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible federation / negotiation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `DestinationUnapproved`, `DataScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purpose_scope`, `decision_ref`, `provider_scope`, `policy_edition`, `minimal_fields`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic capability F exists with protocol P selected and schema edition missing; catalogue preserves missing schema and compatibility unverified.

Apply [I05](../../../INTEGRATIONS-ACCEPTANCE-169.md#i05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
