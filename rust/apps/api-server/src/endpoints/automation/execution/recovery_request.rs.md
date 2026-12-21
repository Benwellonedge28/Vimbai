# Ownership

This file owns the recovery request contract for Api Server `endpoints/automation/execution`. The planned target `src/endpoints/automation/execution/recovery_request.rs` appears in the [pinned master](../../../../API-SERVER-DESIGN.md) at source line 3216.


Exact planned placement: [pinned master](../../../../API-SERVER-DESIGN.md) at source line 3216; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For recovery request, retain original operation, scoped revision and durable resume checkpoint. A timeout is outcome-unknown until the owner resolves it. Delegation boundary: registered internal business actions with independent owner receipts, not arbitrary execution.

Reconciliation rule: Recovery-request descriptor retains original review identity and pending outcome separately from a new review count.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
recovery request
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible recovery request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Fixture review R5 unresolved and recovery requested for R5; report one original review and unknown outcome.

Apply [A08](../../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
