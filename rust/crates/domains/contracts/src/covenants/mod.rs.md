# Ownership

This file owns the proposed `covenants::mod` Contracts boundary. Implement it at `src/covenants/mod.rs` after the corresponding qualified gates are available.

Exact planned location: [pinned master](../../CONTRACTS-DESIGN.md) line 1317; design only, not implementation or execution evidence.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose covenant reference and assessment state with no accounting authority. Do not assert compliance from incomplete measurement or comparison data.

Reconciliation rule: Covenant observations retain the applicable original clause and observation period separately from any determination. Exact direct child contracts: `affirmative_covenant_reference.rs`, `assessment_schedule.rs`, `compliance_result_reference.rs`, `covenant_assessment.rs`, `covenant_breach.rs`, `covenant_reference.rs`, `covenant_requirement.rs`, `cure_period_reference.rs`, `financial_covenant_reference.rs`, `financial_measure_reference.rs`, `negative_covenant_reference.rs`, `operational_covenant_reference.rs`, `reconciliation.rs`, `reporting_covenant_reference.rs`, `waiver_reference.rs`.

# Integration

```text
operative covenant and independently measured facts
   ↓
covenants::mod
   ↓
Contracts project/compliance view
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish IncomparableMeasure / ComplianceUnknown. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `covenant_id, assessment_period, metric_basis, decision_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific proposed acceptance (NotRun): Two reports with equivalent totals refer to different clause editions; present separate observations and no inferred compliance.

See [C11](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c11). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
