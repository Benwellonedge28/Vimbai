# Ownership

This file owns the endpoints / organisations module surface contract for Api Server `endpoints/organisations`. The planned target `src/endpoints/organisations/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 1194.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 1194; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `configuration.rs`, `create.rs`, `governance/`, `list.rs`, `membership/`, `retrieve.rs`, `routes.rs`, `update.rs`. Imports perform no work and confer no authority.

Reconciliation rule: Organisation facade presents owner-recorded organisation and membership state independently, without deriving membership from the existence of a resource. Direct child contracts: `configuration.rs`, `create.rs`, `list.rs`, `retrieve.rs`, `routes.rs`, `update.rs`.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / organisations module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / organisations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture organisation O and invitation I pending; list both owner records and assert membership remains absent.

Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
