# Batch 215 — Common temporal and reference qualification
Frozen architecture; Accounting independent. Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7.

| Provider / blob | Observed evidence | Required acceptance |
|---|---|---|
| clock.rs / 7d656493ea94c194df5e14d12ef5bfac27a9383e | 10–14 wall clock f64 fallback zero | distinguish epoch from failure; injected clock and deterministic replay |
| dates.rs / c6a2e8b74659c24ef1981631cfe21b09d854d615 | 156–158 malformed components default zero; 175–185 year/month and 31-day fallback; 195–199 defaults; 224 offset fallback | reject malformed components on strict path; leap years, month boundaries, offset validation, overflow and roundtrip; retain legacy compatibility until approved migration |
| currencies.rs / 13388348dddf5744e8a45cab3c223aea784210bc | 21,39,44,52,69 public lookup, precision, formatting, conversion and equality | unknown code rejection on strict path; exact conversion; positive rates; explicit rounding and same-currency policy |
| iso_currencies.rs / c16034b4a11abc8c199742f77ce7c98422919e23 | 23 static catalogue; 810 lookup; 816 catalogue | edition provenance, unique codes, historical applicability and reproducible lookup; completeness not verified |
| document_money.rs / fabb46fc940676e3b61a220314d82361ecbcc5a0 | 25–26 f64 conversion and default | exact lexemes, missing/null/invalid distinction, positive rates, no silent zero |

## Entry sequence
1. Verify pinned baseline and existing Rust tests. 2. Qualify existing temporal and currency contracts against strict error semantics and resource budgets. 3. Verify reference edition provenance before admission. 4. Qualify lossless exchange-rate ingestion with G2. 5. Verify legacy compatibility with G5 and record independent evidence. No new contracts or dependencies admitted. No Rust execution or source edits. All gates remain open. Selected lexical evidence only.

- `common/rust/crates/common/assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md` SHA-256 `d4eb7bd1af205397218f9d087d997f8ee2e49dc9b249a5e46722eff8914a3df9`
- `common/rust/crates/common/assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` SHA-256 `054d80af86ce47340b650b01dcf5e1f1fe5364710a41d7b4cf1606deee98cbbd`
- `common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md` SHA-256 `5b51609b6340af3704d2822cc9a1e253c61c9cf936db7ca045cb63397a5a2927`
- `common/rust/crates/common/assurance/INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md` SHA-256 `ad52452e17ebb6d44a795ccd60774a774558928a0d1c8ee1db7d089859bb3916`
- `common/rust/crates/common/assurance/LOSSLESS-WIRE-REPRESENTATION-QUALIFICATION.md` SHA-256 `f6326c688465228e669de075f75c4b60a0cb97b118fc4a51431e822d0d683051`
- `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` SHA-256 `c8b627686d0cfd409d39ff3c61a105b787f237a41159c1a57f2ba9871b2ce695`
- `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md` SHA-256 `60f3b6658319bb63ab697c0c7d2e6928eb9c9e107ef1ea0a6fd889f42ecafff3`
- `common/rust/crates/common/assurance/TEMPORAL-HISTORICAL-QUALIFICATION.md` SHA-256 `dd4bceb00903f15435d98bc2742be105cbcdac3b5685c53a6b39c757b87aef95`
- `common/rust/crates/common/assurance/TEMPORAL-REFERENCE-PREREQUISITE-CLOSURE.md` SHA-256 `2a7823c81c2f039c1d89e408eade2fe1265d9bbc44b18815b0faf4ffa3ea986b`
- `common/rust/crates/common/assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md` SHA-256 `9947fa27fdff47f83b6c0e52d8db1fbc42f972d1bfceec55ae0cf20246a2a390`