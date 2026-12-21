# Ownership

This file owns the participants contract for Api Server `endpoints/payroll`. The planned target `src/endpoints/pensions/participants.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 1705.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:1705](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L1705).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For participants, validate the applicable endpoints / pensions interface against its edition and scope. Separate requests, qualified outcomes and unknown response states. Delegation boundary: approved time, payroll recognition and separately verified settlement.

**File-specific invariant:** A pensions participant descriptor binds an opaque participant reference to a scheme edition and independently supplied enrollment and contribution observation statuses. Historical approved-time/payroll recognition wording describes separate upstream evidence and is not pensions participant, benefit or settlement authority.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
participants
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible participants work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Given synthetic pensions participant IDs P1 and P2 with scheme editions R1 and R2, the owner-supplied participation observations Pending and Unknown and contribution observations NotRun remain distinct; no enrollment, contribution processing or real identity access occurs.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a08`. This is design qualification only; execution and owner acceptance remain NotRun.
