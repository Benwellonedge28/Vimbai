# Ownership

This file owns the international / double taxation module surface contract for Taxation `international/double_taxation`. The planned target `src/international/double_taxation/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1499.

Exact repository placement verified against pinned master line 1499; planned design only, not implementation evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `credit_limitation.rs`, `double_tax_relief.rs`, `double_taxation_context.rs`, `exemption_method.rs`, `foreign_tax_credit.rs`, `tax_sparing_binding.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Preserve provenance and scope of external tax treatment references, not calculated or approved relief. Direct owner-local children: double_taxation_context.rs, foreign_tax_credit.rs, exemption_method.rs, credit_limitation.rs, tax_sparing_binding.rs, double_tax_relief.rs.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
international / double taxation module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible international / double taxation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two reviewed credit candidates cite different source periods; keep separate and do not infer relief from matching nominal values.

Apply [D](../../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
