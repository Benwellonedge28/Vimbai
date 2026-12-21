# Ownership

This file owns the deterministic execution contract for Compliance `rule_engine/execution`. The planned target `src/rule_engine/execution/deterministic_execution.rs` appears in the [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 728.

Exact planned placement: [pinned master](../../../COMPLIANCE-DESIGN.md) at source line 728; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Attach deterministic execution to the exact rule engine / execution record, retain source edition and distinguish observation, approval and independent evidence.

Reconciliation rule: For a harmless mock document checklist, identical supplied descriptors and source cut should yield identical ordered observation metadata, not an actual compliance result.

# Integration

```text
approved control requirements and qualified observed tests
   ↓
deterministic execution
   ↓
reviewable control conclusions
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible deterministic execution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Present toy record IDs R1, R2 and R3 twice in reversed order at same cut; read stable by ID with no new findings.

Apply [L](../../../COMPLIANCE-ACCEPTANCE-162.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
