# Ownership

This file owns the transfer pricing / documentation module surface contract for Taxation `transfer_pricing/documentation`. The planned target `src/transfer_pricing/documentation/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1601.

Exact repository placement verified against pinned master line 1601; planned design only, not implementation evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `comparability_evidence.rs`, `country_by_country_binding.rs`, `documentation_requirements.rs`, `local_file_binding.rs`, `master_file_binding.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Preserve distinct report kind and edition plus comparability source provenance. Direct owner-local children: master_file_binding.rs, local_file_binding.rs, country_by_country_binding.rs, comparability_evidence.rs, documentation_requirements.rs.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
transfer pricing / documentation module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible transfer pricing / documentation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Local and aggregate reports have identical titles but different scope identities; neither satisfies the other reference automatically.

Apply [D](../../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
