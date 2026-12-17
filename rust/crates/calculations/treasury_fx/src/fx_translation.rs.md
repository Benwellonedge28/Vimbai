# Translation rate-by-item model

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
