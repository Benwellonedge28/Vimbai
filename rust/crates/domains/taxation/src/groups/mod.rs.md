# Ownership

This file owns the groups module surface contract for Taxation `groups`. The planned target `src/groups/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 1619.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `group_eligibility.rs`, `group_entry.rs`, `group_exit.rs`, `group_loss_relief.rs`, `group_membership_binding.rs`, `group_reconciliation.rs`, `group_registration.rs`, `group_tax_assessment.rs`, `group_vat_binding.rs`, `intercompany_tax_adjustment.rs`, `joint_liability.rs`, `tax_group.rs`, `tax_group_registry.rs`. Importing them does not activate policy or perform an external action.

Group references preserve separate member identities and source reporting periods; combined claims require complete member evidence.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
groups module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible groups module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three members are listed but only two have observation data; group view remains incomplete and names missing member.

Apply [D](../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
