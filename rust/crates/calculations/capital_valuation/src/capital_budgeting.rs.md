# Budget appraisal and ranking

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `capital-budgeting-analyze` and `capital-allocation-allocate`.

| Rule | Where it is tested |
| --- | --- |
| Projects rank by their worth before rounding, and by id when it is the same (B103-25-A) | `the_worth_ranks_before_it_is_rounded` |
| `capital_budget_limit` is kept, and five projects are the most | `the_money_there_is_decides_how_many` |
| The rate of return is the real one and never ranks (B103-25-B) | `the_rate_is_the_real_one` |
| The score with strategy; a project without a rate or a strategic value is named and not scored | `strategy_counts_in_the_score` |

Pinned source: [rust/crates/calculations/capital_valuation/src/capital_budgeting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/capital_budgeting.rs). Git blob `dd9a6b0fdb6f3b70ea098292d9ebfc1a269329ac`.

**Observed at the pin.** analyse_capital_budget derives NPV and PI; modeled IRR is rate+NPV/investment×.1 rather than solved root.

**Implementation and preservation contract.** Preserve compatibility label but expose evidence distinction; no authorization or recommendation as approval.

**Acceptance and floor.** At rate0 investment100 flow120 NPV20, PI1.2, modeled rate.02; zero investment separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Approximate IRR cannot drive a qualified rank

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `dd9a6b0fdb6f3b70ea098292d9ebfc1a269329ac`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns advisory scoring; Finance owns policy and funding decisions.

**Typed input and preconditions:** Scoped immutable ProjectIds, ExactNpvEvidence, optional certified IRR bracket, Currency, RankMethod and stable ties by ProjectId.

**Required result:** Under NpvDescendingV1 rank exact present values, then project ID ascending, and expose IRR separately if qualified. No capital draw, resource reserve or authorization.

**Failure/no-effect boundary:** Do not pass legacy IRR nudge as verified, or map ranked list to an optimal approved portfolio. Unaligned scenarios fail.

**Acceptance cases (NotRun):**

- B103-25-A: Exact NPVs 9.999 and 10.001 both display 10.00 yet second ranks first.
- B103-25-B: Positive legacy IRR proxy with absent qualified evidence remains NotSupplied and cannot change NPV ranking.


## Capital budgeting compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of capital budgeting. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/capital_budgeting.rs`, line 14. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. analyse_capital_budget derives NPV and PI; modeled IRR is rate+NPV/investment×.1 rather than solved root. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Capital budgeting compatibility and qualified results
   ↓
Scoped capital budgeting compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: At rate0 investment100 flow120 NPV20, PI1.2, modeled rate.02; zero investment separate. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
