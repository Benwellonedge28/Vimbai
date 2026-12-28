# Batch 225 — Historical currency catalogue and FX provider qualification

Pinned source: Benwellonedge28/Vimbai@20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Complete paginated reads: iso_currencies.rs (c16034b4a11abc8c199742f77ce7c98422919e23; 19,551 characters), fx.rs (dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18; 16,162 characters). Both final offsets null. Refines Batches 215–216 and existing contracts, not new architecture.

| Symbol | Observed behavior | Acceptance obligation |
|---|---|---|
| IsoCurrency | code, name, minor units only | immutable edition and effective denomination identity; no inference from code alone |
| ISO_4217 | static rows including ZWG and ZWL | preserve historical references; independently validate completeness and provenance, not merely row count |
| find | normalized code lookup | strict effective-date and edition resolution; retain legacy lookup as compatibility projection |
| catalogue | JSON code/name/precision/count | retain legacy shape; qualify versioned reference evidence separately |
| Item | five coarse categories | compatibility vocabulary only; Accounting selects recognition and measurement policy |
| Rates | closing, average, historical Money | explicit directed rate evidence and policy edition; no implicit suitability |
| Rates::for_item | fixed category-to-rate mapping | legacy adapter; caller-authorized policy for fair value, transaction dates and representative averages |
| difference | restated minus carried | signed exact arithmetic; Accounting determines gain/loss classification and liability orientation |
| restated | delegates to converted | preserve exact intermediate, evidence and explicit quantization |
| Translated | five aggregate amounts | validate source completeness, currency and measurement context before reconciliation |
| Translated::cumulative_translation_adjustment | residual of assets/liabilities/equity/income/expenses | preserve residual as calculation, not proof or posting authority |
| Translated::balances | subtracts its own computed residual | independent expected totals and adjustment evidence; reject incomplete input |
| gap | rejects zero, embeds 5% cutoff and 2-place rounding | reject negative rates; explicit threshold and rounding policy; distinguish unavailable from below threshold |
| Rate | pair, Money, day, source | immutable observation identity, revision and effective/knowledge time evidence |
| Rate::new | normalizes strings without validation | checked construction on strict path; no malformed date, invalid pair or nonpositive rate |
| Rate::is_for | textual directed pair match | validated denomination identities and direction |
| RateTable | Vec of rate rows | immutable supplied snapshot; no network or persistence ownership |
| RateTable::new | accepts arbitrary rows | validate snapshot and conflicts before authoritative use |
| RateTable::rows | exposes input order | preserve original evidence; deterministic canonical selection independent of insertion order |
| RateTable::in_force | shape-only date check; latest effective day across sources | calendar validation, knowledge cutoff, explicit source priority and conflict handling |
| RateTable::latest | maximum effective day | distinguish latest recorded from effective as-of; no future rate substitution |
| RateTable::official_against_market | selects two sources by day, no strict date validation | validated date and rate evidence; missing market explicit; returns rates not calculated gap |

## Proposed acceptance fixtures (not executed)
- Synthetic editions with a withdrawn or reused code: resolve only against the specified effective date and edition; ambiguous overlap fails; retain original amount and denomination. ZWG/ZWL catalogue presence alone does not establish validity dates.
- Reject 2026-02-30, zero and negative FX rates, invalid currency pairs and missing provenance on strict path. Legacy compatibility remains until G5 call-site qualification.
- Two observations on the same effective date with different sources or revisions: select only by supplied policy and knowledge cutoff; conflicting equal-priority observations return ambiguity. Reordering rows must not change an authoritative result. A late-arriving correction must not alter a previously pinned result.
- No rate before requested date returns unavailable; future-effective rate is not silently selected. Offline missing snapshot returns unavailable.
- Synthetic official 36 and market 45 yield exact 25% gap before presentation; test explicit thresholds above and below 25%; negative rates rejected.
- Independently supplied expected adjustment must detect a missing or altered translated component; existing balances() alone cannot detect it. Accounting owns classification, recognition and adjustment policy; Ledger Core owns commitments. No posting from Common.
- Compare valid legacy outputs and error handling before changing signatures; no new dependency edges or Rust files authorized.

## Existing evidence routes
- `common/rust/crates/common/specifications/currency/DENOMINATION-HISTORY-CONTRACT.md` SHA-256 `2e77ec3d5e0b3a9fb912f914da89882582df585d4f98f55ba59901936ee388c0`
- `common/rust/crates/common/specifications/currency/IDENTITY-AND-DENOMINATION.md` SHA-256 `4d97199774bd80d51aa1d8fce5887a3e1b91154d34bc31d2cf76f8e3c5120471`
- `common/rust/crates/common/specifications/market_data/MARKET-OBSERVATION-SELECTION-CONTRACT.md` SHA-256 `99bde60adf62b0651a38d6aed411b9590c2145328368d30874131ef5a5af9254`
- `common/rust/crates/common/specifications/market_data/OBSERVATION-PROVENANCE.md` SHA-256 `dcda951e986c6654031e0abf57bbb0139d77ea768987b8449dfce92555aa7ca7`
- `common/rust/crates/common/assurance/COMMON-IDENTITY-HASH-FX-LEGACY-PROJECTION-QUALIFICATION.md` SHA-256 `a1117a627a304875f2c379459761eb482ed751f2966ed9691329898fe2838f10`
- `common/rust/crates/common/assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` SHA-256 `054d80af86ce47340b650b01dcf5e1f1fe5364710a41d7b4cf1606deee98cbbd`
- `common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md` SHA-256 `5b51609b6340af3704d2822cc9a1e253c61c9cf936db7ca045cb63397a5a2927`

Eleven of thirteen providers assessed in current tranches. Money and lib remaining. Catalogue accuracy against official external editions, consumer call sites, executable conformance and all admission gates remain open. No source changes or architecture redesign.
