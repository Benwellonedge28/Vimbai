# Translation rate-by-item model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The books of a foreign company in another currency, by IAS 21. Address `foreign-currency-translation-translate`. Costs and debts are sent below zero.

| Rule | Where it is tested |
| --- | --- |
| All net assets are translated at the closing rate, stock and buildings as well; income at the average rate; the difference is what is left over, and the one on goodwill is added | `a_foreign_company_is_translated_by_ias_21` |

One rate stands for all that was there before this year. A company with several earlier rates has to send their weighted average.

Pinned source: [rust/crates/calculations/treasury_fx/src/fx_translation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/fx_translation.rs). Git blob `2b65ce40a2afeba6ce642fd2ec2bf200c672c6aa`.

**Observed at the pin.** translate_financials chooses rates by monetary flag, returns detail classification and separately computes modeled translation adjustment.

**Implementation and preservation contract.** Keep branch outputs and compatibility rounding, not authoritative consolidated statement or compliance.

**Acceptance and floor.** Same item as monetary vs nonmonetary at different rates, adjustment fixture proves only documented items contribute.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Differentiate line sum from converted aggregate

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2b65ce40a2afeba6ce642fd2ec2bf200c672c6aa`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations prepares translated amounts; Accounting owns treatment and report approval.

**Typed input and preconditions:** Ordered LineId, ItemClass, exact Money, RateRevision per line, FunctionalCurrency, PresentationCurrency, Scale, AggregationMode.

**Required result:** Expose rounded line sum and rounded aggregate as separate values if requested, with signed delta defined as line sum minus aggregate. Pin report mode and trace actual rate assignments.

**Failure/no-effect boundary:** No undocumented balancing line. Mismatched currency, duplicate lines, missing rate evidence or mode version blocks qualification; CTA is separately interpreted by Accounting.

**Acceptance cases (NotRun):**

- B103-09-A: Two raw outputs of 0.005 at scale 2 HalfEven produce rounded lines 0.00 + 0.00, aggregate 0.01, signed delta −0.01.
- B103-09-B: A report that claims line sum 0.01 for those rounded lines fails acceptance even though aggregate is 0.01.


## Fx translation compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of fx translation. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/fx_translation.rs`, line 8. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. translate_financials chooses rates by monetary flag, returns detail classification and separately computes modeled translation adjustment. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Fx translation compatibility and qualified results
   ↓
Scoped fx translation compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Same item as monetary vs nonmonetary at different rates, adjustment fixture proves only documented items contribute. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
