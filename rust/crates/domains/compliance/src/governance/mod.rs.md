# Ownership

This file owns the governance module surface contract for Compliance `governance`. The planned target `src/governance/mod.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 1120.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Expose mapped local interfaces: `board_requirement.rs`, `committee_requirement.rs`, `conflict_of_interest_requirement.rs`, `constitutional_requirement.rs`, `delegated_authority_requirement.rs`, `fiduciary_obligation.rs`, `governance_evidence.rs`, `governance_obligation.rs`, `governance_profile.rs`, `governance_review.rs`, `related_party_requirement.rs`, `reserved_decision_requirement.rs`, `trustee_requirement.rs`. Importing them does not activate policy or perform an external action.

Expose supplied governance references and their respective review editions without conferring permissions.

# Integration

```text
approved control requirements and qualified observed tests
   ↓
governance module surface
   ↓
reviewable control conclusions
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible governance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A governance reference identifies policy P1 and an unlinked review R2; preserve both as separate evidence.

Apply [L](../../COMPLIANCE-ACCEPTANCE-162.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
