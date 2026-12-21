# Ownership

This file owns the transitions module surface contract in Actuarial `transitions`. Planned Rust target: `src/transitions/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 552. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `absorbing_state`, `actuarial_state`, `competing_transition`, `markov_reference`, `multiple_decrement`, `multiple_increment`, `semi_markov_reference`, `state_definition`, `state_occupancy`, `transition_definition`, `transition_intensity`, `transition_matrix`, `transition_probability`, `transition_projection`, `transition_validation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Expose only declared aggregate financial-state modules and propagate validation failures without generating an occupancy projection as a side effect.

# Integration

```text
Approved aggregate financial-state probabilities
   ↓
transitions module surface
   ↓
Actuarial state projections
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid transitions records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `states`, `cohort_ref`, `period`, `matrix_ref`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Route approved Open-to-Closed mass 1/5 plus Open remainder 4/5 through the validation child. Remove the transition scope and request projection; expect it blocked with the validation failure, not a projected number.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
