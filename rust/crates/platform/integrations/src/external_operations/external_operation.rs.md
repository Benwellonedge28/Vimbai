# Ownership

This file owns the external operation contract for Integrations `external_operations`. The planned target `src/external_operations/external_operation.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1356.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1356; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Separate durable local staging, external transport, provider processing and owner effect. Only separately confirmed Banking, ledger or domain results may upgrade the business state. Accept a typed operation from an approved owner under a registered connector contract. Use original-operation reconciliation; no generic remote execution or arbitrary network workflow.

Reconciliation rule: External operation descriptor identifies original operation ID, requested record scope and revision separately from observed owner outcome.

# Integration

```text
qualified application request and provider/owner evidence
   ↓
external operation
   ↓
scoped reconciliation and authorized read consumers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible external operation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `ConflictingReference`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_evidence_ref`, `external_reference`, `owner_effect_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock Q references catalogue revision 3, result absent and revision2 recorded. Display requested3 and recorded2 separately, no operation sent.

Apply [I03](../../INTEGRATIONS-ACCEPTANCE-169.md#i03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
