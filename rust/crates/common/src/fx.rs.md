# Exchange difference and translation arithmetic

Pinned source: [rust/crates/common/src/fx.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/fx.rs). Git blob `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`.

**Observed at the pin.** Defines Item and Rates and uses exact decimals to choose closing for monetary, average for income/expense and historical for equity/nonmonetary; computes signed exchange and translation results.

**Implementation and preservation contract.** Keep item classifications and signs, no live quote, compliance determination or ledger posting; callers prove each rate and item nature.

**Acceptance and floor.** Compare monetary versus stock at different closing/historical rates; signed gain/loss and retained translation difference.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Effective time and recorded rate tie

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns quote shape; authorized rate repository owns immutable quotes; Accounting owns policy selection.

**Typed input and preconditions:** QuoteRevision, DirectedPair, EffectiveDate, RecordedAt, SnapshotCut, AllowedSourceSet, source precedence and max age.

**Required result:** Select latest eligible effective date not after business date, recorded by snapshot cut, then explicit source precedence. Distinct unresolved equal-priority revisions disagreeing on value are Conflict. Persist the selected revision and selection profile with derived evidence.

**Failure/no-effect boundary:** No future quote, inverse or cross pair fallback, stale-rate substitute, invalid civil date or implicit insertion-order tie. No owner receipt from rate selection.

**Acceptance cases (NotRun):**

- B103-04-A: Two eligible USD→EUR quotes on same day at 0.82 and 0.84 with same precedence produce Conflict regardless of order.
- B103-04-B: The 0.80 Monday quote known at the cut is retained if Tuesday 0.81 is recorded after the cut, assuming both satisfy max age.


## Tied effective-date FX observations

### Ownership

This file owns deterministic directional rate eligibility and explicit tie behavior.

### Does not own

This file does not own approving sources, market instructions, or posting financial effects.

### Invariants

Legacy in_force chooses the max eligible date for a pair. A qualified selection also checks supplied source admission and exact edition, retains provenance, and stops on conflicting rate observations at the same chosen date absent authorized tie precedence. No inversion or triangulation without explicit caller-supplied qualified rule.

### Integration

~~~text
Pinned directional rate table and cutoff
   ↓
Tied effective-date FX observations
   ↓
Treasury and calculation inputs
~~~

### Scalability

Filter a stream under a fixed revision; a partial page cannot prove unique eligible observation.

### Determinism

Pin policy, source eligibility and effective instant/day; input row order cannot resolve conflicts.

### Resource safety

Keep rate selection pure and exact; do not fetch or invent missing market inputs.

### Errors

RateCoverageIncomplete, RateTieConflict, NoEligibleRate.

### Serialization

Rate row identity, oriented pair, exact rate, source edition and effective cutoff.

### Testing

**Proposed; NotRun.** Two admitted same-day USD/EUR observations disagree; both input orders produce the same conflict. A later effective day cannot qualify for the current cut.
