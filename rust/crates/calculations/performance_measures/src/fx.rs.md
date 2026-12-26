# Fixed-table FX and hedge estimate

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Changing money from one currency to another, and the cost of protecting an amount against a change of the rate. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| The caller sends the rate. Without one the request is refused; until 2026-12-26 a table of fixed rates was used | `a_conversion_uses_the_rate_that_was_sent_and_never_guesses_one` |
| A hedge needs `spot_rate`, the rate of today | `a_hedge_without_a_forward_rate_uses_the_spot_rate_and_needs_one` |
| Long amounts keep every digit | `long_amounts_keep_every_digit` |
| The possible loss is an amount. Until 2026-12-26 it was 100 times too large | `a_hedge_reports_the_loss_as_an_amount` |

Pinned source: [rust/crates/calculations/performance_measures/src/fx.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/fx.rs). Git blob `312bca9e0d0f4cda64a35d2766563a810533430f`.

**Observed at the pin.** rate_of uses embedded quote units per USD; convert uses to/from ratios and caller-supplied date behavior; hedge substitutes spot when forward_rate is zero.

**Implementation and preservation contract.** No live-rate claim, settlement instruction or qualified Book valuation. Preserve legacy table, ratio direction, date and six-decimal display on existing interface.

**Acceptance and floor.** Same-currency ratio 1, unsupported currency error, inverse displayed rates and omitted-forward hedge fallback all qualified separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Separate illustrative table from qualified quotes

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `312bca9e0d0f4cda64a35d2766563a810533430f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Performance Measures owns compatibility analytics; rate authority supplies independently sourced quotes.

**Typed input and preconditions:** Exact SourceAmount, Pair, AsOf, QuoteRevision, RatePurpose, MethodVersion and ScenarioLabel.

**Required result:** Estimated static-table results remain clearly marked legacy or illustrative; only scoped positive quote evidence supports an exact qualified conversion, retaining method and quote revision.

**Failure/no-effect boundary:** A date parameter cannot make a static table historical evidence. Hedge results remain advisory and cannot discharge obligations or create a journal.

**Acceptance cases (NotRun):**

- B103-10-A: Two dates queried against unchanged pinned static RATES do not certify either date; preserve legacy output surface.
- B103-10-B: A qualified EUR result for USD 10.00 with authorized directed rate 0.82 is exactly EUR 8.20, without a posting or settlement receipt.


## Fx legacy behavior and qualified evidence

### Ownership

This file owns the fx interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/performance_measures/src/fx.rs`, line 26. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. rate_of uses embedded quote units per USD; convert uses to/from ratios and caller-supplied date behavior; hedge substitutes spot when forward_rate is zero. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Fx legacy behavior and qualified evidence
   ↓
Fx result reader and synthetic compatibility harness
~~~

### Scalability

No semantic limit is imposed on scoped rows. Return capacity or incomplete state rather than silently truncate.

### Determinism

Freeze input edition, identity, applicable units and deterministic ordering at the owner boundary.

### Resource safety

Use safe Rust and bounded work; preserve prior authoritative records on error, stop or unavailable dependencies.

### Errors

Distinguish missing evidence, incompatible inputs, incomplete coverage and dependency unavailable.

### Serialization

Retain the current wire shape for compatibility; keep qualification and provenance explicit and distinguish missing from verified zero.

### Testing

**Proposed; NotRun.** Same-currency ratio 1, unsupported currency error, inverse displayed rates and omitted-forward hedge fallback all qualified separately. Verify legacy compatibility separately and do not report an effect absent owner evidence.
