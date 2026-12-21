# Ownership

This file owns the international / minimum tax module surface contract for Taxation `international/minimum_tax`. The planned target `src/international/minimum_tax/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1516.

Exact repository placement verified against pinned master line 1516; planned design only, not implementation evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `constituent_entity_binding.rs`, `covered_tax_binding.rs`, `effective_tax_rate_binding.rs`, `global_minimum_tax_context.rs`, `minimum_tax_assessment.rs`, `safe_harbour.rs`, `top_up_tax.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Retain externally supplied assessment and reviewed basis descriptors independently; no threshold or legal conclusion is supplied here. Direct owner-local children: global_minimum_tax_context.rs, constituent_entity_binding.rs, covered_tax_binding.rs, effective_tax_rate_binding.rs, top_up_tax.rs, safe_harbour.rs, minimum_tax_assessment.rs.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
international / minimum tax module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible international / minimum tax module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic assessment reference names edition A while a supplied basis cites B; flag unresolved linkage without recalculation.

Apply [D](../../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
