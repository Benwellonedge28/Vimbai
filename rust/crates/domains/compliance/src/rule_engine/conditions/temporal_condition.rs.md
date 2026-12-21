# Ownership

This file owns the temporal condition contract for Compliance `rule_engine/conditions`. The planned target `src/rule_engine/conditions/temporal_condition.rs` appears in the [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 715.

Exact planned placement: [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 715; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Keep temporal condition pinned to original source scope and time basis. Completeness, compatible numeric meaning and original owner references are required before promotion.

Reconciliation rule: A synthetic document date comparison uses provided date basis and explicit missing values, without computing legal deadlines.

# Integration

```text
approved control requirements and qualified observed tests
   ↓
temporal condition
   ↓
reviewable control conclusions
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible temporal condition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy checklist references date Jan 3 and date basis B1; a second record has no date. Return recorded comparison facts and second unavailable, not defaulted.

Apply [L](../../../COMPLIANCE-ACCEPTANCE-162.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
