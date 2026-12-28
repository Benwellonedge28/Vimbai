# Batch 248 — Original design recovery index

Pinned commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Repository Manager filename search under `rust/crates/common`, literal `.md`, content=false. Three pages (cursors 9.0, 17.0, then null); traversal complete, no skipped entries reported. Paths below relative to that root. SHA values are Git blob identifiers, not SHA-256 archive digests. Discovery only: original contents not yet retrieved or compared.

| Path | Git blob | Status |
|---|---|---|
| `COMMON-DESIGN.md` | `20b75c7e5d886b8e054936f8b787249acbd42aaf` | Located; content pending |
| `actuarial/ACTUARIAL-DESIGN.md` | `123943ac36d3c75931b5ebe23c74d00effa22137` | Located; content pending |
| `calendar/CALENDAR-DESIGN.md` | `94e7f702d5e14c2a68409efc01699015f4f31e11` | Located; content pending |
| `classification/CLASSIFICATION-DESIGN.md` | `b56c73111d55faf0e16dea4d5e64b85ee1e7723e` | Located; content pending |
| `commodities/COMMODITIES-DESIGN.md` | `bac9922ef3e7a2ba951c4ace305a9728e8c6d32f` | Located; content pending |
| `contracts/CONTRACTS-DESIGN.md` | `295e61934bf3f6b7f895f89fda4ac56a06d970` | Located; content pending |
| `currency/CURRENCY-DESIGN.md` | `5182f7e3b4c568b4928582775f023bce7c8ae712` | Located; content pending |
| `economic_events/ECONOMIC-EVENTS-DESIGN.md` | `20cd9052b778ea455d540bd00769872ce47399e0` | Located; content pending |
| `financial_instruments/FINANCIAL-INSTRUMENTS.md` | `e72ed406ace20b4fbe4012841a8c694b2fe944f4` | Located; content pending |
| `financial_math/FINANCIAL-MATH-DESIGN.md` | `aaf25aab10e376d01c374a42d373fae98a836e86` | Located; content pending |
| `internationalisation/INTERNATIONALISATION-DESIGN.md` | `027a0a043adc0c03874e80f8c0e63d54b5bc2bbc` | Located; content pending |
| `jurisdiction/JURISDICTION-DESIGN.md` | `0d6c56d878649ac717061b1866a3c49567cf1ccf` | Located; content pending |
| `market_data/MARKET-DATA-DESIGN.md` | `bae53cddb130fea9e866167b79fc828ba6ac73ac` | Located; content pending |
| `standards/STANDARDS-DESIGN.md` | `15f8923e25d4163a8f2c3c89e8f33e550484bbed` | Located; content pending |
| `statistics/STATISTICS-DESIGN.md` | `d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3` | Located; content pending |
| `units/UNITS-DESIGN.md` | `9d90742eb0d3b764136a062c43311490ec6462e2` | Located; content pending |
| `valuation/VALUATION-DESIGN.md` | `3b1e0352940bf0e44552fb998ffdd1cf564eca36` | Located; content pending |

## Recovery and freeze protocol

Retrieve every original at the pinned commit, following offsets to completion. Preserve exact bytes where available and verify Git blob identity; distinguish reconstructed text from verified bytes. Map each original requirement to retained normative contracts, explicit supersession, or unresolved conflict. Preserve original file paths and all historical evidence. The Currency working supplement explicitly states that original bytes must be merged before replacement approval. Do not treat discovery as semantic reconciliation. Resolve consumer-specific assumptions using CI-01–12; do not add consumer dependencies. No new graph edges, canonical contract edits, or implementation gate closures. Final freeze remains pending original content recovery, signatures, ownership, precedence and owner approval.
