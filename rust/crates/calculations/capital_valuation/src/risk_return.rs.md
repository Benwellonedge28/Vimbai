# Risk-return heuristics

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `risk-return-analyze`, new on 2026-12-26.

| Rule | Where it is tested |
| --- | --- |
| Return, movement and the ratios of an asset | `what_an_asset_earned_for_its_risk` |
| The risk of all together is that of what they earned together (B103-26-A) | `assets_that_move_against_each_other_have_no_risk_together` |
| Other dates or fewer returns are refused (B103-26-B) | `returns_from_other_dates_are_refused` |
| Without returns there is no risk to show | `without_returns_there_is_no_risk_to_show` |

There is no efficient frontier: nothing here looks for one. The four fixed points are gone.

Pinned source: [rust/crates/calculations/capital_valuation/src/risk_return.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/risk_return.rs). Git blob `9b5f20ebf552e2078fbb0f23fd6b337e19ac8190`.

**Observed at the pin.** analyze_risk_return uses population statistics, downside variance or full fallback, mean deviation times .8, fixed frontier and information ratio alpha/.1.

**Implementation and preservation contract.** Explicitly label constants, not an optimized allocation or market conclusion.

**Acceptance and floor.** All positive returns use full fallback; changed portfolio inputs leave fixed frontier points stable.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Distinguish portfolio variance from placeholder frontier

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9b5f20ebf552e2078fbb0f23fd6b337e19ac8190`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns statistics; market data owner supplies exact aligned series.

**Typed input and preconditions:** AssetIds, exact return vectors, common observation dates, exact weights summing to one, variance definition and budget.

**Required result:** Qualified population variance uses exact portfolio return per date (sum weighted observations), then average squared deviation; no frontier output without independent optimizer definition.

**Failure/no-effect boundary:** Reject unequal or missing date vectors and unsupported negative weights. Placeholder frontier is never certified.

**Acceptance cases (NotRun):**

- B103-26-A: Equal weights on aligned opposite series (.1,−.1) and (−.1,.1) yield exactly zero portfolio variance.
- B103-26-B: One date swapped for a different date rejects even if each vector has two entries.


## Risk return compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of risk return. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/risk_return.rs`, line 20. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. analyze_risk_return uses population statistics, downside variance or full fallback, mean deviation times .8, fixed frontier and information ratio alpha/.1. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Risk return compatibility and qualified results
   ↓
Scoped risk return compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: All positive returns use full fallback; changed portfolio inputs leave fixed frontier points stable. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
