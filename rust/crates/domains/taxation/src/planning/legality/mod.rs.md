# Ownership

This file owns the planning / legality module surface contract for Taxation `planning/legality`. The planned target `src/planning/legality/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2194.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2194](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2194).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `anti_avoidance_binding.rs`, `disclosure_requirement.rs`, `economic_substance.rs`, `legal_uncertainty.rs`, `professional_review_binding.rs`, `statutory_eligibility.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves opaque supplied source-rule review descriptor and exact scenario edition, not legal/anti-avoidance advice or determination. Import changes no financial or authority state. Exact direct Rust planned child contracts: statutory_eligibility.rs, economic_substance.rs, anti_avoidance_binding.rs, disclosure_requirement.rs, professional_review_binding.rs, legal_uncertainty.rs. Direct owner-local child contracts: `anti_avoidance_binding.rs.md`, `disclosure_requirement.rs.md`, `economic_substance.rs.md`, `legal_uncertainty.rs.md`, `professional_review_binding.rs.md`, `statutory_eligibility.rs.md`.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
planning / legality module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible planning / legality module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two toy legality review metadata rows share label but different hypothetical jurisdiction/source references and one missing review. Reader no legal finding.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#d`. This is design qualification only; execution and owner acceptance remain NotRun.
