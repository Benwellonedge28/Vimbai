# Discounted cash flow primitives

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to `rust/crates/domains/finance/src/net_present_value.rs` and `discounting.rs`, which have the same sums in exact decimals and answer at `/net-present-value/*` and `/npv`. No address used this file.

Pinned source: [rust/crates/calculations/capital_valuation/src/dcf.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/dcf.rs). Git blob `97842f6a066fa7b3e153275a953bfe039a78b484`.

**Observed at the pin.** npv discounts flows/includes positive residual/subtracts initial; npv_percent scales input; profitability_index guards denominator.

**Implementation and preservation contract.** Preserve percent versus fraction and residual guard. No confirmed fair value.

**Acceptance and floor.** Initial100 flow121 rate10 percent NPV10 PI1.1; compare decimal equivalent and negative residual excluded.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Pin discount timing and fraction convention

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `97842f6a066fa7b3e153275a953bfe039a78b484`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns NPV; Finance supplies approved scenario and timing.

**Typed input and preconditions:** Nonnegative InitialOutlay, indexed same-currency net flows, residual at final period, rate r > −1, scenario and horizon declared.

**Required result:** Compute −outlay plus sum flow at t divided by (1+r)^t and final residual discounted once. Return exact NPV and presentation separately.

**Failure/no-effect boundary:** No floating-label promotion; incorrect period order, duplicate t or invalid rate fail. Missing final horizon blocks residual valuation.

**Acceptance cases (NotRun):**

- B103-20-A: Outlay 100, year-one 110 and r=.10 returns NPV 0 exactly.
- B103-20-B: Residual 10 at year one with zero net flow and r=.25 returns 8 before outlay; never add it at t=0.


## Dcf compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of dcf. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/dcf.rs`, line 12. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. npv discounts flows/includes positive residual/subtracts initial; npv_percent scales input; profitability_index guards denominator. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Dcf compatibility and qualified results
   ↓
Scoped dcf compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Initial100 flow121 rate10 percent NPV10 PI1.1; compare decimal equivalent and negative residual excluded. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
