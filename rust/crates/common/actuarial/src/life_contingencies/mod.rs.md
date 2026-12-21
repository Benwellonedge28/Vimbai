# Ownership

This file owns the life contingencies module surface contract in Actuarial `life_contingencies`. Planned Rust target: `src/life_contingencies/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 570. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `actuarial_accumulated_value`, `actuarial_present_value`, `contingency_validation`, `contingent_cash_flow`, `contingent_payment`, `death_contingency`, `deferred_contingency`, `dependent_lives`, `disability_contingency`, `expected_payment`, `joint_life`, `last_survivor`, `multiple_life`, `payment_probability`, `survival_contingency`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Composition must keep a child calculation's financial trigger, timing and evidence distinct; validating a contingency cannot invoke payout or turn modeled input into an actual observation.

# Integration

```text
Approved actuarial table and scheduled amounts
   ↓
life contingencies module surface
   ↓
Financial contingent payment math
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid life contingencies records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved table edition, cohort interval and exact state identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use supplied approved aggregate actuarial parameters, no individual or mechanistic inference.

# Errors

Use typed TableMissing / InvalidProbability / CoverageMissing / UnsupportedTransition outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `payment_ref`, `contingency`, `amount_currency`, `period`, `probability`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Dispatch a synthetic USD50 contingent benefit through the approved expectation child with weight 1/5 and get USD10 as estimated. Passing that same aggregate to validation verifies its basis only and must return no payment or journaling effect.

Shared acceptance context: See [D144-B](../../ACTUARIAL-ACCEPTANCE-144.md#d144-b) (NotRun). Verify compatible exact mass and distinct absent versus qualified zero. Include one explicit violation of the file-level invariant and compare scoped outcomes.
