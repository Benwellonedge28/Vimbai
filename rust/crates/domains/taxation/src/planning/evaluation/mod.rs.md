# Ownership

This file owns the planning / evaluation module surface contract for Taxation `planning/evaluation`. The planned target `src/planning/evaluation/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2183.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2183](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2183).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `estimated_savings.rs`, `implementation_cost.rs`, `net_benefit_binding.rs`, `projected_tax.rs`, `return_on_investment_binding.rs`, `sensitivity_binding.rs`, `strategy_interaction.rs`, `uncertainty_assessment.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves hypothetical scenario descriptor, supplied method/assumption edition and modeled result/coverage metadata, no tax advice or optimization recommendation. Import changes no financial or authority state. Exact direct Rust planned child contracts: projected_tax.rs, estimated_savings.rs, implementation_cost.rs, net_benefit_binding.rs, return_on_investment_binding.rs, strategy_interaction.rs, uncertainty_assessment.rs, sensitivity_binding.rs. Direct owner-local child contracts: `estimated_savings.rs.md`, `implementation_cost.rs.md`, `net_benefit_binding.rs.md`, `projected_tax.rs.md`, `return_on_investment_binding.rs.md`, `sensitivity_binding.rs.md`, `strategy_interaction.rs.md`, `uncertainty_assessment.rs.md`.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
planning / evaluation module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible planning / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D](../../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock scenario evaluation records show equal totals but differ input/basis and one incomplete. Reader keeps them provisional, suggests no strategy.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#d`. This is design qualification only; execution and owner acceptance remain NotRun.
