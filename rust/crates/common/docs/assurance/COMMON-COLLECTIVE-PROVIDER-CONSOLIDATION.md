# Batch 227 — Collective Common provider consolidation
Archive-only synthesis of B222–226. Pinned source evidence inherited from those batches; no fresh repository retrieval. Work packages are proposed groupings, not FC identifiers or graph edges. All implementation admission remains open.
## Deduplicated work packages
| Group | Existing providers | Corrective obligation | Acceptance fixture (not executed) |
|---|---|---|---|
| WP01 | money.rs, numbers.rs | Signed allocation, checked division, exact arithmetic, rounding and resource budgets | 0.02 / three equal weights; negative mirror; zero divisor; extreme scale |
| WP02 | money.rs, document_money.rs | Strict decoding, missing versus zero, six-decimal boundary, legacy float isolation | 9007199254740993 string versus number; null; historical wire fixtures |
| WP03 | currencies.rs, iso_currencies.rs | Versioned denomination, validation, presentation precision | Unknown code; withdrawn code; pinned edition |
| WP04 | dates.rs, clock.rs | Strict civil date and instant validation, checked arithmetic, clock failure | 1900-02-29; malformed offset; NaN; overflow |
| WP05 | fx.rs, currencies.rs | Effective and knowledge time, provenance, deterministic conflict handling, conversion | Same-day conflict; late revision; no prior rate; negative rate |
| WP06 | normal.rs, numbers.rs | Numerical accuracy, tail stability, input validation, explicit approximation | CDF tails; zero volatility; invalid inputs; independent oracle |
| WP07 | ids.rs, hash.rs | Identifier scope, digest compatibility and resource assurance | Concurrent identifiers; SHA-256 vectors; streaming equivalence |
| WP08 | ledger.rs | Strict replay evidence and scalable projection, no posting authority | Malformed amount; empty party; stable order; large replay |
| WP09 | lib.rs, all public exports | Compatibility, policy ownership, secret lookup and migration | Legacy fixtures; overwrite behavior; zero/NaN classification; lookup precedence |

WP01 owns rounding and arithmetic; WP02 owns encoding, not arithmetic; WP03 owns denomination, not FX selection; WP04 owns temporal validation, not rate policy; WP05 reuses those providers; WP06 owns approximate numerical algorithms, not monetary posting; WP07 does not own identity or security policy; WP08 is projection only; WP09 coordinates migration, not duplicate implementations.
## Specialist traceability (candidate relevance, not dependency binding)
| Specialist | Existing triplet | Existing G3 routes | Candidate work packages |
|---|---|---:|---|
| currency | FC-440, FC-441, FC-442 | 7 | WP01, WP02, WP03, WP05 |
| financial_instruments | FC-443, FC-444, FC-445 | 14 | WP01, WP04, WP06 |
| units | FC-446, FC-447, FC-448 | 7 | WP01, WP06 |
| commodities | FC-449, FC-450, FC-451 | 7 | WP01, WP03, WP07 |
| jurisdiction | FC-452, FC-453, FC-454 | 3 | WP04, WP07 |
| calendar | FC-455, FC-456, FC-457 | 3 | WP04 |
| classification | FC-458, FC-459, FC-460 | 2 | WP07 |
| standards | FC-461, FC-462, FC-463 | 2 | WP04, WP07 |
| market_data | FC-464, FC-465, FC-466 | 10 | WP03, WP04, WP05 |
| valuation | FC-467, FC-468, FC-469 | 21 | WP01, WP05, WP06 |
| financial_math | FC-470, FC-471, FC-472 | 12 | WP01, WP06 |
| actuarial | FC-473, FC-474, FC-475 | 8 | WP04, WP06 |
| economic_events | FC-476, FC-477, FC-478 | 5 | WP04, WP07, WP08 |
| contracts | FC-479, FC-480, FC-481 | 6 | WP01, WP04, WP07 |
| statistics | FC-482, FC-483, FC-484 | 14 | WP06 |
| internationalisation | FC-485, FC-486, FC-487 | 5 | WP02, WP03, WP04, WP09 |

## Evidence references
- `common/rust/crates/common/assurance/COMMON-COLLECTIVE-SPECIALIST-IMPLEMENTATION-ENTRY.md` SHA-256 `4f356f7f00b770fecc35e885e33d15426c9f41307c1f35cdf8f3c1eda0e69db3`
- `common/rust/crates/common/assurance/COMMON-SPECIALIST-PREREQUISITE-ROUTING-QUALIFICATION.md` SHA-256 `1a93a4424b5519088484ecee79e2a0d8fd0de8736db0100cad2549cd16db3726`
- `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-01.md` SHA-256 `48eb7f570da4e428e3c4b8a262e1055e7223d37e84b612782552c32224ceb342`
- `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-02.md` SHA-256 `52ad0763c8483ba42115da2a8730543bedb02b49b0a2aa0559e0d5f444dbb877`
- `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-03.md` SHA-256 `43bbf43bda6ad920d79404d178d33665002d3a7a3119bbeafe7047bcf0440b94`
- `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-04.md` SHA-256 `1bc7b7115ce0e2e61bfb67b00b603e01e7f0dfe4764a73d7fecfda25afebad56`
- `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-05.md` SHA-256 `627550f3394ca7f809e95ac52b6a67323fb0b408727b01257b252fcae434e3cc`

## Admission and sequencing
Prioritize allocation termination, silent zero and invalid temporal input as proposed triage; do not edit source before approval. Search actual consumers at pinned commit; classify import, call, reexport, test or comment; resolve aliases and feature contexts; record exact path and blob. Compile and execute existing fixtures only after authorization. Preserve all 126 routes and 48 specialist contracts; no route admitted by this table. No Rust execution, independent oracle validation or consumer call-site inspection in this batch. G1–G7 and E1–E6 open. Common frozen; Accounting independent; Ledger Core unchanged.
