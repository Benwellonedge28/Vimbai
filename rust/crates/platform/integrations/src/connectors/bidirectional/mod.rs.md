# Ownership

This file owns the connectors / bidirectional module surface contract for Integrations `connectors/bidirectional`. The planned target `src/connectors/bidirectional/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 613.

Exact planned location: [pinned master](../../../INTEGRATIONS-DESIGN.md) line 613; design only, not implementation or execution evidence.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. Expose the mapped local interfaces: `acknowledgement_binding.rs`, `exchange_binding.rs`, `reconciliation_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: The bidirectional record surface distinguishes exchange observation, independently supplied acknowledgement and reconciliation result across directions. Exact direct child contracts: `acknowledgement_binding.rs`, `exchange_binding.rs`, `reconciliation_binding.rs`.

# Integration

```text
approved provider registry and scoped consumer request
   ↓
connectors / bidirectional module surface
   ↓
integration qualification
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible connectors / bidirectional module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Outbound E1 has supplied transport receipt, inbound E2 only descriptor; preserve both directions and unresolved reconciliation.

Apply [I01](../../../INTEGRATIONS-ACCEPTANCE-169.md#i01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
