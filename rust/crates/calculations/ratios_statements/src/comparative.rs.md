# Comparative statement simulations

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `comparative-statements-analyze`, `-horizontal`, `-trend`, `-variance` and `-example`, all new on 2026-12-26. Nothing could reach this file before.

| Rule | Where it is tested |
| --- | --- |
| The periods are those the company sent, and are compared line by line | `the_periods_are_those_the_company_sent` |
| One period is compared with nothing | `one_period_is_compared_with_nothing` |
| A line that is not there is named; a period sent twice or without a name is refused | `a_line_that_is_not_there_is_named_and_a_wrong_period_is_refused` |
| Made-up periods are only at `-example`, which says `synthetic` | `the_example_says_that_it_is_made_up` |
| A cost is better when it is less, and from nothing there is no percentage | `a_cost_is_better_when_it_is_less` |
| Any figures over time, with how much they grew each step | `figures_over_time` |
| The result beside the budget | `the_result_beside_the_budget` |

Pinned source: [rust/crates/calculations/ratios_statements/src/comparative.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/comparative.rs). Git blob `77e1b1cef492ff9cddeaac78ea3af99c574449f9`.

**Observed at the pin.** generate_periods uses synthetic10m and linear five-percent step; analyze clamps1–10 and gates trend/ratios; horizontal_items uses last two periods or empty.

**Implementation and preservation contract.** Label generated figures synthetic; preserve clamp and distinct standalone response shapes.

**Acceptance and floor.** Request0/11 yields1/10 periods; five periods ends12m; one-period horizontal empty; negative actual-budget signed.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Require observed paired periods

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `77e1b1cef492ff9cddeaac78ea3af99c574449f9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ratios Statements qualifies metrics; Reporting owns selected snapshot.

**Typed input and preconditions:** Entity, MetricVersion, prior and current period bounds, source revisions, exact amounts and common currency/unit.

**Required result:** Require distinct ordered compatible periods; report current minus prior and exact change divided by prior. Zero base yields UndefinedZeroBase with the exact delta retained.

**Failure/no-effect boundary:** Generated demo estimates, inconsistent periods or unresolved FX provide no qualified comparison.

**Acceptance cases (NotRun):**

- B103-11-A: Current USD 500 versus prior 400 gives delta 100 and exact ratio 1/4.
- B103-11-B: Prior 0 and current 10 yields delta 10 and undefined change; legacy synthetic base does not qualify.


## Comparative compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of comparative. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/comparative.rs`, line 12. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. generate_periods uses synthetic10m and linear five-percent step; analyze clamps1–10 and gates trend/ratios; horizontal_items uses last two periods or empty. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Comparative compatibility and qualified results
   ↓
Scoped comparative compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Request0/11 yields1/10 periods; five periods ends12m; one-period horizontal empty; negative actual-budget signed. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
