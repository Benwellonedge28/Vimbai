<!-- Taxation controlled entity assessment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the controlled entity assessment contract for Taxation `international/controlled_entities`. The planned target `src/international/controlled_entities/controlled_entity_assessment.rs` appears in the pinned master at source line 1513.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Use authorized reference metadata and policy verification only. Do not provide avoidance strategies, evasion, regulatory bypass, actual tax advice or filing instruction. Preserve assumptions and opposing jurisdiction references separately without treating a scenario as an operative conclusion. For controlled entity assessment, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control.

# Integration

~~~text
authorized jurisdiction records and approved policy/method evidence
   ↓
Taxation controlled entity assessment contract
   ↓
defensive review and scenario reporting
~~~

# Scalability

No semantic limit is imposed on eligible controlled entity assessment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QualificationUnresolved`, `PolicyConflict`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `JurisdictionRefs`, `ScenarioId`, `EffectivePeriod`, `CaseSource`, `AnalysisStatus`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Overlapping source claims and two plausible applicable frameworks in a synthetic fixture require supervised review; no automatic selection or claim of accepted treatment. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Keep the numeric values equal but substitute the scoped controlled entity assessment evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
