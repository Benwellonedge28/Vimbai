# Fixed-table FX and hedge estimate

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
