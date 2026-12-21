# Ownership

This file owns the anti avoidance module surface contract for Taxation `anti_avoidance`. The planned target `src/anti_avoidance/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2242.

Exact repository placement verified against pinned master line 2242; planned design only, not implementation evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. Expose mapped local interfaces: `anti_avoidance_context.rs`, `artificial_arrangement_signal.rs`, `economic_substance.rs`, `general_anti_avoidance_rule.rs`, `hybrid_mismatch.rs`, `interest_limitation.rs`, `mandatory_disclosure.rs`, `professional_review_binding.rs`, `risk_escalation_binding.rs`, `specific_anti_avoidance_rule.rs`, `thin_capitalisation.rs`, `treaty_abuse_binding.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: The facade composes externally reviewed concern and rule references as inert metadata only. No legal conclusion, automated accusation or tax-avoidance method belongs here. Exact direct children: anti_avoidance_context.rs, general_anti_avoidance_rule.rs, specific_anti_avoidance_rule.rs, economic_substance.rs, artificial_arrangement_signal.rs, interest_limitation.rs, thin_capitalisation.rs, hybrid_mismatch.rs, treaty_abuse_binding.rs, mandatory_disclosure.rs, risk_escalation_binding.rs, professional_review_binding.rs.

# Integration

```text
authorized jurisdiction records and approved policy/method evidence
   ↓
anti avoidance module surface
   ↓
defensive review and scenario reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible anti avoidance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic review references cite different source editions for the same fictional entity; preserve both as unresolved rather than selecting a rule or claiming misconduct.

Apply [D](../../TAXATION-ACCEPTANCE-162.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
