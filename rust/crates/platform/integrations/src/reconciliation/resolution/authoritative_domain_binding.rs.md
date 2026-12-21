# Ownership

This file owns the authoritative domain binding contract for Integrations `reconciliation/resolution`. The planned target `src/reconciliation/resolution/authoritative_domain_binding.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1461.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1461; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Separate durable local staging, external transport, provider processing and owner effect. Only separately confirmed Banking, ledger or domain results may upgrade the business state. For authoritative domain binding, record the reconciliation / resolution fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Domain reconciliation metadata links original integration record and independently returned owning-domain result, without substituting transport acceptance for applied business state.

# Integration

```text
qualified application request and provider/owner evidence
   ↓
authoritative domain binding
   ↓
scoped reconciliation and authorized read consumers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible authoritative domain binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `ConflictingReference`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_evidence_ref`, `external_reference`, `owner_effect_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock Q import accepted by adapter, domain receipt missing. Display adapter acceptance and domain effect unknown, no mutation.

Apply [I03](../../../INTEGRATIONS-ACCEPTANCE-169.md#i03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
