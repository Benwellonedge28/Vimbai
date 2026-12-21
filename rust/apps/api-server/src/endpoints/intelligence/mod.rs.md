# Ownership

This file owns the endpoints / intelligence module surface contract for Api Server `endpoints/intelligence`. The planned target `src/endpoints/intelligence/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 3150.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:3150](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L3150).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `analysis.rs`, `approved_operation.rs`, `evidence.rs`, `explanations.rs`, `recommendation_review.rs`, `recommendations.rs`, `routes.rs`, `scenario_evaluation.rs`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly routes.rs, analysis.rs, recommendations.rs, explanations.rs, scenario_evaluation.rs, evidence.rs, recommendation_review.rs, approved_operation.rs child descriptors; proposal, approval and effect reports remain distinct; catalogue inspection cannot invoke an intelligent operation. Direct owner-local child contracts: `analysis.rs.md`, `approved_operation.rs.md`, `evidence.rs.md`, `explanations.rs.md`, `recommendation_review.rs.md`, `recommendations.rs.md`, `routes.rs.md`, `scenario_evaluation.rs.md`.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / intelligence module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / intelligence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect toy operation proposal Staged and owner approval Unknown. Preserve direct entries and nonqualified effect, no execution.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a08`. This is design qualification only; execution and owner acceptance remain NotRun.
