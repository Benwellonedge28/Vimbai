# Ownership

This file owns the customs module surface contract for Taxation `customs`. The planned target `src/customs/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 1341.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `ad_valorem_excise.rs`, `classification/`, `customs_authority_binding.rs`, `customs_context.rs`, `duties/`, `excisable_product.rs`, `excise_assessment.rs`, `excise_definition.rs`, `excise_quantity.rs`, `excise_relief.rs`, `excise_suspension.rs`, `specific_excise.rs`, `valuation/`. Importing them does not activate policy or perform an external action.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
customs module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible customs module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D](../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L1341) declares this planned module, not an active implementation. Extend [D](../../TAXATION-ACCEPTANCE-162.md#d) using isolated synthetic fixtures only.

Two synthetic frameworks overlap with insufficient qualified applicability evidence. Record distinct inputs and require supervised review rather than choosing a real treatment.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
