# Batch 243 — Common design freeze qualification

Status: freeze preparation, not final design approval or implementation admission. Source baseline 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Full fresh reads: Cargo.toml (314 characters, blob e18af7884027933ae32f74721af173324037c3f8); src/lib.rs (3728 characters, blob 73ad8040a697df04af553b24bb660f5b624d1a4a). Manifest declares serde, serde_json, bigdecimal via workspace; resolved graph not verified. Facade forbids unsafe code and exposes 12 modules plus Money, MoneyError and service_id. No source changes.

## Public facade disposition
Preserve Money identity. py_round, py_round2 and py_float_repr are legacy float projections, not exact numeric authority. py_round accepts caller precision and falls back to input on parse failure; qualify resource use and nonfinite values. favorable_adverse maps positive to Favorable and all other values to Adverse, including zero and NaN; retain legacy behaviour only, not generic sign semantics. with_id silently leaves nonobject JSON unchanged; preserve compatibility and specify checked alternative only through existing admission process. secret_from and secret_from_environment resolve VIMBAI_JWT_SECRET then JWT_SECRET; this deployment convention is not generic policy. Keep compatibility until authorized migration, no new ownership or dependency edge. Public ledger module requires boundary qualification, not automatic removal. Existing tests are not executed.

## CI-01–12 source disposition
CI-01/04/05: legacy facade contains variance and deployment conventions; generic target must isolate these. CI-02: direct manifest has no domain dependencies; resolved graph pending. CI-03: no registration visible in facade; external fixture pending. CI-06: checked input contracts specified, execution pending. CI-07/08/09: independent build and external fixture evidence pending. CI-10: legacy fallbacks prevent universal conformance claim. CI-11: preserve public exports and historical wire editions; compile fixtures pending. CI-12: Batch 242 separates provider readiness from migration; independent ratification pending.

## Freeze controls and precedence
Preserve all historical documents as evidence. COMMON-DESIGN.md is an archival draft with older baseline and pending status, not a final normative release. PUBLIC-INTERFACE-CONTRACT.md PI-01–08 remains controlling; its early coverage header is historical. COLLECTIVE-IMPLEMENTATION-HANDOVER.md is an indexed handover, not semantic certification. Its older consumer inventory entry condition is subject to Batch 242's owner-directed separation: provider design and additive readiness are independent; actual cutover and legacy retirement require consumer evidence. Do not silently rewrite historical gate records. A final freeze decision must explicitly resolve precedence, approve the normative document set and retain an immutable digest index.

## Freeze acceptance checklist
FZ-01: archive integrity and manifest verified. FZ-02: canonical 487 contracts and 126 routes preserved byte-for-byte through unchanged source documents. FZ-03: review all sixteen specialist working designs and normative specifications for conflicting ownership and policy assumptions. FZ-04: resolve outstanding type/signature and candidate dispositions without silently admitting 15 candidates. FZ-05: reconcile historical status and gate language with consumer independence; explicit precedence register. FZ-06: verify all normative cross-references and work-package digests, distinguish historical evidence from normative text. FZ-07: owner approves digest-bound final design baseline. FZ-08: preserve all implementation gates open until actual evidence qualifies. FZ-01 and preservation check pass in this batch; FZ-03–07 remain open. No claim of full semantic review of 256 inherited Common documents.

## Next
Review specialist designs and normative specification consistency, then produce freeze index and unresolved decision register. No further named-consumer inspection required for independent Common design freeze. No changes to Accounting or Ledger Core. No Rust tests, no new edges, no implementation admission.


## Batch 396 — collective normative precedence register (proposed for owner ratification)

All 17 authoritative design candidates are individually consolidated, not frozen. Historical status statements remain evidence. The following interpretation applies to every indexed design, including embedded historical documents. No chronological rule alone can amend a canonical contract.

| Rule | Controlling interpretation |
|---|---|
| NP-01 | Owner-approved governance and ADR-003/R1 control package placement; root-internal default, no automatic standalone package admission. |
| NP-02 | CO-01–20, DA-01–36, OVL-001–300 and FC-001–487 control their respective scopes. Conflicts between controlling registers require explicit resolution, not arbitrary ordering. |
| NP-03 | PI-01–08 and CI-01–12 control public interfaces and consumer independence. Earlier named-consumer entry conditions apply to migration/cutover, not independent provider design qualification. |
| NP-04 | Specialist functional requirements retain original coverage; illustrative signatures, trees and proposed dependencies cannot admit physical files, symbols or edges. |
| NP-05 | Money remains authoritative; six-decimal journal wire is not a global internal precision cap. Historical float adapters remain compatibility only. |
| NP-06 | No hardcoded consumers, reverse domain imports or arbitrary business caps. Explicit budgets and typed failures remain required. |
| NP-07 | Historical inspection status is superseded only by recorded later closure evidence. Consolidation does not establish exhaustive verbatim recovery, implementation or D4. |
| NP-08 | All 312 G3 bindings including 126 specialist routes remain open; 15 numerical candidates remain unadmitted. No design freeze can silently close implementation gates. |
| NP-09 | Original acceptance criteria remain traceable; provider qualification, migration, system assurance and final approval are distinct. |
| NP-10 | Unresolved exact type, signature, ownership or graph conflicts block qualification; preserve evidence and seek explicit disposition. |

### Scope index and pre-B396 fingerprints

| Design | SHA-256 (unchanged in B396) |
|---|---|
| `common/rust/crates/common/COMMON-DESIGN.md` | `f7212a7eac432fa849113bd48d8f79ae43fd01d85e4f1c7187c15fa914488ec1` |
| `common/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md` | `1dadb87b2760e9b87d013e97b4d94e072e702d52d19814039da703c04988af01` |
| `common/rust/crates/common/calendar/CALENDAR-DESIGN.md` | `6606765a2347c15a6a402dde43c20240ae6ce913d19060aee5615b597ebaa166` |
| `common/rust/crates/common/classification/CLASSIFICATION-DESIGN.md` | `569af4f54c60b46aea3b43b9e78bdeef73d850ca6dd126b9d4c1f5a9996db8c9` |
| `common/rust/crates/common/commodities/COMMODITIES-DESIGN.md` | `2f561c859f1ca5fba843e2a4b471c683b521211b45604236c5ed2fce89583b8e` |
| `common/rust/crates/common/contracts/CONTRACTS-DESIGN.md` | `5a4c9b2b51bbee83af9c99a863eda519c3eec95fb3b2c64372a0ed8150840a39` |
| `common/rust/crates/common/currency/CURRENCY-DESIGN.md` | `408501078090b3ef718fcaaae8828dd18465b36a8ebdc789e1bbc42d38581f36` |
| `common/rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md` | `e0fb5cbe463bb6490b4890da7b63200b1b768da31728be331b3787a1f1d58984` |
| `common/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md` | `47a8f3fbb760ec151c0beea720b63cdcfc90cf1acbe50a89915b94a040eb7c1c` |
| `common/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md` | `5ef9f2bdd4b36b35e52cb81d6e3de6e1558d52baeef2ac8020b1c7470b2488b2` |
| `common/rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md` | `dc25d12962042d26ec484f4a662edd6ed2dfb35c891aefa24e4153b3f8a3150f` |
| `common/rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md` | `22fc92c9e1b581e95d7696f8e68e063913c43661a6d82f27c595010ef3b95dec` |
| `common/rust/crates/common/market_data/MARKET-DATA-DESIGN.md` | `049321be800f9efe225340cd8fb79cc05382eb7a741da17dd761f099d61500a2` |
| `common/rust/crates/common/standards/STANDARDS-DESIGN.md` | `1e8d250ede30edb4848527511367ecbd980275fdb8541e168c9009b5816d0db7` |
| `common/rust/crates/common/statistics/STATISTICS-DESIGN.md` | `5b8ef4afd92992d19df842363c94b6729f43b402b7b7a1c6b0689788449b9744` |
| `common/rust/crates/common/units/UNITS-DESIGN.md` | `2a1ec6bbb9cbef1bd53364113eb8973d76b30e3eea7687bbc6f63c7edb7f2e69` |
| `common/rust/crates/common/valuation/VALUATION-DESIGN.md` | `fa61634d8d062fe40abfd674aca7e9f50bf633edc6e9edb63bb911fc8d611841` |

### Status conflict dispositions

Opening pending-confirmation statements in Classification, Standards, Commodities, Financial Mathematics, Statistics, Market Data, Valuation, Actuarial and Internationalisation are historical; later closure sections record individual consolidation or source confirmation. Root Common opening older baseline and proposed status are archival, not current repository certification. Units embedded older supplements are historical. Currency and Calendar retain their B390/B392 controlling interpretations. Other specialist closure statements remain subject to NP-07. Do not infer source completeness from headings alone.

FZ-05: precedence register drafted and indexed; owner ratification and unresolved semantic conflict qualification remain pending. FZ-03/04/06 remain open; FZ-07 not granted. FZ-01/02/08 preserved. No fresh repository audit, Rust execution, implementation admission, Accounting or Ledger Core changes. This is a scope and status reconciliation, not exhaustive clause-level verification.


## B397 — cross-reference and digest qualification

Archive B396 manifest and all 17 B396 design fingerprints verified against exact bytes. All 487 public contract identifiers present. All 312 G3 assessment references resolve uniquely by basename. The following inventories count distinct canonical IDs mentioned, not proof of a complete signature or implementation.

| Evidence family | Documents | Distinct canonical IDs mentioned |
|---|---:|---:|
| SIGNATURE-RECONCILIATION.md | 8 | 400 |
| IMPLEMENTATION-WORK-PACKAGES.md | 11 | 487 |

| Evidence path | Canonical IDs mentioned | SHA-256 |
|---|---:|---|
| `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-SIGNATURE-RECONCILIATION.md` | 60 | `83ecf96930b433c9f758fb6473c6ff26aa84e3e37af67c62b73740d5d24c892d` |
| `common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-SIGNATURE-RECONCILIATION.md` | 56 | `87a7664293a436b3c4227c59f8f1aae1381545e5911c975749c01648816faec9` |
| `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-SIGNATURE-RECONCILIATION.md` | 54 | `36648a6f60d3bb929a75aedabc3c6391a2cb122fe702f3611434012588246be7` |
| `common/rust/crates/common/assurance/FOUNDATIONAL-SIGNATURE-RECONCILIATION.md` | 65 | `aefe1b57fcd33240a8ff2ebff61b54d8e3cd8bf3d5ac10152dc2185f0bfafd2b` |
| `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-SIGNATURE-RECONCILIATION.md` | 41 | `c6b6d0508f8c429ac872b347a41202d213493eeeb01ec4763e8ff1b7ebb19583` |
| `common/rust/crates/common/assurance/MARKET-VALUATION-SIGNATURE-RECONCILIATION.md` | 38 | `30da516a3f2be1f339d0de1b967954fe21de8e78b460e8edae991e4b559c776c` |
| `common/rust/crates/common/assurance/NUMERICAL-MONETARY-SIGNATURE-RECONCILIATION.md` | 42 | `5d6f5d2a50137c0ed1c0b2d615f69f4e5ee2ebd45be05e938b7f68c05ef8e4b8` |
| `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md` | 51 | `60f3b6658319bb63ab697c0c7d2e6928eb9c9e107ef1ea0a6fd889f42ecafff3` |
| `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 70 | `fc1e13178bfc5ca4943719eee246ef6bf27953ac356c025d4082a0580c1137d3` |
| `common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 157 | `f0783ad92da399a03f63e60ec6f5fdac36a92baab5c75f0bc0e728f0a7e3e0f9` |
| `common/rust/crates/common/assurance/FILE-LEVEL-IMPLEMENTATION-WORK-PACKAGES.md` | 487 | `18392416e3916b9aacc97227c80c15a03179466efc9a0145f88f21dab76227c4` |
| `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 68 | `de98e8f1c305192b3b586f2864df726008c694db13b8f3ba21b13935f9308ea4` |
| `common/rust/crates/common/assurance/FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 68 | `972de2775b45420badebcc8956037a3d3d2fdd89758418ad15dfe55c4ed03f4a` |
| `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 50 | `c91ff25429a0489ba357eaf9aa5d2eb0514101636722952e1fe71123661c858a` |
| `common/rust/crates/common/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 52 | `422d0292b4af79fd648fc6865d10ebc1b5d9ac5a939f4fa3e970d5bc6b46f400` |
| `common/rust/crates/common/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | `84255dbc1b9482cf85c0cccf25a8ff91bc85ae5ad0787f39791b818d75947895` |
| `common/rust/crates/common/assurance/NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 41 | `88ea27344ecede43ae20549cf6909a75beca2c8703585f5c537b2d06a6485067` |
| `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 63 | `c8b627686d0cfd409d39ff3c61a105b787f237a41159c1a57f2ba9871b2ce695` |
| `common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 87 | `175ca850e9308eb9bf5a2ae903443c16b62ee1f204e75e4815a6c7cb4520158c` |

Literal relative Markdown link scan: 8 occurrences, 4 unresolved archive targets. This excludes inline code references, external URLs and heading anchors. Unresolved targets require classification, not automatic deletion or creation.
- `common/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md` → `CONTINGENT-PROJECTION-CONTRACT.md`
- `common/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md` → `SOLVER-AND-CURVE-CONTRACT.md`
- `common/rust/crates/common/statistics/STATISTICS-DESIGN.md` → `ESTIMATION-AND-REPLAY-CONTRACT.md`
- `common/rust/crates/common/valuation/VALUATION-DESIGN.md` → `MEASUREMENT-REPRODUCIBILITY-CONTRACT.md`

FZ-06 remains open for semantic cross-reference completeness, source blob verification and exact signature-to-work-package consistency. Digest checks establish byte identity, not authenticity or correctness. No new canonical contracts or edges; all implementation gates remain open. No Accounting or Ledger Core changes.


## B398 — Corrective reference and supporting-contract qualification

Four relative links corrected in place to existing specifications. Historical B396/B397 fingerprints remain historical; the following digest transitions supersede them for the four changed designs only. No specification content changed.

| Design | Correct relative target | Prior SHA-256 | Current SHA-256 |
|---|---|---|---|
| `common/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md` | `../specifications/actuarial/CONTINGENT-PROJECTION-CONTRACT.md` | `1dadb87b2760e9b87d013e97b4d94e072e702d52d19814039da703c04988af01` | `de8f4a8f7fe1241aa29c510d71cd285cf6789123acc141846e3a06e73f48c791` |
| `common/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md` | `../specifications/financial_math/SOLVER-AND-CURVE-CONTRACT.md` | `5ef9f2bdd4b36b35e52cb81d6e3de6e1558d52baeef2ac8020b1c7470b2488b2` | `8cda915b4781a09577e6898dd3b7c2315f034ae98a6ddb1226e33a3fbb4d3e52` |
| `common/rust/crates/common/statistics/STATISTICS-DESIGN.md` | `../specifications/statistics/ESTIMATION-AND-REPLAY-CONTRACT.md` | `5b8ef4afd92992d19df842363c94b6729f43b402b7b7a1c6b0689788449b9744` | `b15e51e72811f2eb1ea4d8bb110dcd9211e4c2324a6d2577b21d08c7141d22c2` |
| `common/rust/crates/common/valuation/VALUATION-DESIGN.md` | `../specifications/valuation/MEASUREMENT-REPRODUCIBILITY-CONTRACT.md` | `fa61634d8d062fe40abfd674aca7e9f50bf633edc6e9edb63bb911fc8d611841` | `612bd83f38ee47f04ad18b2d97c1039c1c07ad1d6ef38cf0194ad3853763c5e9` |

All 87 identifiers absent from the eight signature reconciliation documents belong to supporting artifacts FC-401–487, not production src paths. They require artifact-specific acceptance, not new public APIs. Tests and benchmarks may need internal harness entry points; those are not public provider exports. This is lexical coverage, not exact symbol qualification.

| FC | Canonical path | Qualification class |
|---|---|---|
| FC-401 | `COMMON-DESIGN.md` | design authority |
| FC-402 | `Cargo.toml` | package manifest |
| FC-403 | `benches/accumulation.rs` | benchmark harness |
| FC-404 | `benches/allocation.rs` | benchmark harness |
| FC-405 | `benches/encoding.rs` | benchmark harness |
| FC-406 | `benches/hashing.rs` | benchmark harness |
| FC-407 | `benches/identifiers.rs` | benchmark harness |
| FC-408 | `benches/monetary.rs` | benchmark harness |
| FC-409 | `benches/numerical.rs` | benchmark harness |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | conformance specification |
| FC-411 | `examples/exact_money.rs` | example compilation |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | normative specification |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | normative specification |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | normative specification |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | normative specification |
| FC-416 | `test_vectors/arithmetic/vectors.json` | vector schema / manifest |
| FC-417 | `test_vectors/compatibility/vectors.json` | vector schema / manifest |
| FC-418 | `test_vectors/cryptographic/vectors.json` | vector schema / manifest |
| FC-419 | `test_vectors/manifest.json` | vector schema / manifest |
| FC-420 | `test_vectors/monetary/vectors.json` | vector schema / manifest |
| FC-421 | `test_vectors/temporal/vectors.json` | vector schema / manifest |
| FC-422 | `tests/allocation/cases.rs` | test harness / assertions |
| FC-423 | `tests/arithmetic/cases.rs` | test harness / assertions |
| FC-424 | `tests/compatibility/cases.rs` | test harness / assertions |
| FC-425 | `tests/concurrency/cases.rs` | test harness / assertions |
| FC-426 | `tests/conformance.rs` | test harness / assertions |
| FC-427 | `tests/conformance/cases.rs` | test harness / assertions |
| FC-428 | `tests/cross_component.rs` | test harness / assertions |
| FC-429 | `tests/cryptography/cases.rs` | test harness / assertions |
| FC-430 | `tests/determinism/cases.rs` | test harness / assertions |
| FC-431 | `tests/encoding/cases.rs` | test harness / assertions |
| FC-432 | `tests/identifiers/cases.rs` | test harness / assertions |
| FC-433 | `tests/monetary/cases.rs` | test harness / assertions |
| FC-434 | `tests/precision/cases.rs` | test harness / assertions |
| FC-435 | `tests/properties/cases.rs` | test harness / assertions |
| FC-436 | `tests/resource_limits/cases.rs` | test harness / assertions |
| FC-437 | `tests/secret.rs` | test harness / assertions |
| FC-438 | `tests/specialists.rs` | test harness / assertions |
| FC-439 | `tests/temporal/cases.rs` | test harness / assertions |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | normative specification |
| FC-441 | `test_vectors/currency/vectors.json` | vector schema / manifest |
| FC-442 | `tests/currency/contracts.rs` | test harness / assertions |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | normative specification |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | vector schema / manifest |
| FC-445 | `tests/financial_instruments/contracts.rs` | test harness / assertions |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | normative specification |
| FC-447 | `test_vectors/units/vectors.json` | vector schema / manifest |
| FC-448 | `tests/units/contracts.rs` | test harness / assertions |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | normative specification |
| FC-450 | `test_vectors/commodities/vectors.json` | vector schema / manifest |
| FC-451 | `tests/commodities/contracts.rs` | test harness / assertions |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | normative specification |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | vector schema / manifest |
| FC-454 | `tests/jurisdiction/contracts.rs` | test harness / assertions |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | normative specification |
| FC-456 | `test_vectors/calendar/vectors.json` | vector schema / manifest |
| FC-457 | `tests/calendar/contracts.rs` | test harness / assertions |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | normative specification |
| FC-459 | `test_vectors/classification/vectors.json` | vector schema / manifest |
| FC-460 | `tests/classification/contracts.rs` | test harness / assertions |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | normative specification |
| FC-462 | `test_vectors/standards/vectors.json` | vector schema / manifest |
| FC-463 | `tests/standards/contracts.rs` | test harness / assertions |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | normative specification |
| FC-465 | `test_vectors/market_data/vectors.json` | vector schema / manifest |
| FC-466 | `tests/market_data/contracts.rs` | test harness / assertions |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | normative specification |
| FC-468 | `test_vectors/valuation/vectors.json` | vector schema / manifest |
| FC-469 | `tests/valuation/contracts.rs` | test harness / assertions |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | normative specification |
| FC-471 | `test_vectors/financial_math/vectors.json` | vector schema / manifest |
| FC-472 | `tests/financial_math/contracts.rs` | test harness / assertions |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | normative specification |
| FC-474 | `test_vectors/actuarial/vectors.json` | vector schema / manifest |
| FC-475 | `tests/actuarial/contracts.rs` | test harness / assertions |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | normative specification |
| FC-477 | `test_vectors/economic_events/vectors.json` | vector schema / manifest |
| FC-478 | `tests/economic_events/contracts.rs` | test harness / assertions |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | normative specification |
| FC-480 | `test_vectors/contracts/vectors.json` | vector schema / manifest |
| FC-481 | `tests/contracts/contracts.rs` | test harness / assertions |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | normative specification |
| FC-483 | `test_vectors/statistics/vectors.json` | vector schema / manifest |
| FC-484 | `tests/statistics/contracts.rs` | test harness / assertions |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | normative specification |
| FC-486 | `test_vectors/internationalisation/vectors.json` | vector schema / manifest |
| FC-487 | `tests/internationalisation/contracts.rs` | test harness / assertions |

FZ-04 remains open: compare exact proposed signatures, type ownership and work-package acceptance; FZ-06 remains open for semantic references and source provenance. No new FC, graph edge, package or implementation admission. No repository refresh or Rust execution.


## B399 — Declaration-to-work-package comparison

Exact text comparison of the first declaration line or Rust fenced declaration against the corresponding work package; path equality asserted for every matched pair. This is not semantic equivalence or compilation.

{'verbatim declaration': 400}

| Contract | Path | Text comparison |
|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | verbatim declaration |
| FC-002 | `src/numeric/decimal/parsing.rs` | verbatim declaration |
| FC-003 | `src/numeric/decimal/comparison.rs` | verbatim declaration |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | verbatim declaration |
| FC-005 | `src/numeric/decimal/canonical.rs` | verbatim declaration |
| FC-006 | `src/numeric/integer/checked.rs` | verbatim declaration |
| FC-007 | `src/numeric/integer/conversion.rs` | verbatim declaration |
| FC-008 | `src/numeric/fractions/rational.rs` | verbatim declaration |
| FC-009 | `src/numeric/fractions/ratio.rs` | verbatim declaration |
| FC-010 | `src/numeric/fractions/percentage.rs` | verbatim declaration |
| FC-011 | `src/numeric/precision/context.rs` | verbatim declaration |
| FC-012 | `src/numeric/precision/exactness.rs` | verbatim declaration |
| FC-013 | `src/numeric/precision/representability.rs` | verbatim declaration |
| FC-014 | `src/numeric/precision/scale.rs` | verbatim declaration |
| FC-015 | `src/numeric/rounding/modes.rs` | verbatim declaration |
| FC-016 | `src/numeric/rounding/quantization.rs` | verbatim declaration |
| FC-017 | `src/numeric/rounding/residual.rs` | verbatim declaration |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | verbatim declaration |
| FC-019 | `src/numeric/approximation/finite.rs` | verbatim declaration |
| FC-020 | `src/numeric/approximation/tolerance.rs` | verbatim declaration |
| FC-021 | `src/numeric/approximation/interpolation.rs` | verbatim declaration |
| FC-022 | `src/numeric/approximation/solvers.rs` | verbatim declaration |
| FC-023 | `src/numeric/approximation/transcendental.rs` | verbatim declaration |
| FC-024 | `src/monetary/representation/amount.rs` | verbatim declaration |
| FC-025 | `src/monetary/representation/currency_amount.rs` | verbatim declaration |
| FC-026 | `src/monetary/representation/signed_amount.rs` | verbatim declaration |
| FC-027 | `src/monetary/arithmetic/addition.rs` | verbatim declaration |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | verbatim declaration |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | verbatim declaration |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | verbatim declaration |
| FC-031 | `src/monetary/arithmetic/division.rs` | verbatim declaration |
| FC-032 | `src/monetary/conversion/exact.rs` | verbatim declaration |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | verbatim declaration |
| FC-034 | `src/monetary/conversion/quantized.rs` | verbatim declaration |
| FC-035 | `src/monetary/allocation/proportional.rs` | verbatim declaration |
| FC-036 | `src/monetary/allocation/weighted.rs` | verbatim declaration |
| FC-037 | `src/monetary/allocation/remainder.rs` | verbatim declaration |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | verbatim declaration |
| FC-039 | `src/monetary/validation/amount.rs` | verbatim declaration |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | verbatim declaration |
| FC-041 | `src/monetary/validation/scale.rs` | verbatim declaration |
| FC-042 | `src/foundation/types.rs` | verbatim declaration |
| FC-043 | `src/foundation/semantics.rs` | verbatim declaration |
| FC-044 | `src/foundation/invariants.rs` | verbatim declaration |
| FC-045 | `src/foundation/capabilities.rs` | verbatim declaration |
| FC-046 | `src/errors/arithmetic.rs` | verbatim declaration |
| FC-047 | `src/errors/compatibility.rs` | verbatim declaration |
| FC-048 | `src/errors/conversion.rs` | verbatim declaration |
| FC-049 | `src/errors/representation.rs` | verbatim declaration |
| FC-050 | `src/errors/resource.rs` | verbatim declaration |
| FC-051 | `src/errors/temporal.rs` | verbatim declaration |
| FC-052 | `src/errors/validation.rs` | verbatim declaration |
| FC-053 | `src/primitives/identifiers/representation.rs` | verbatim declaration |
| FC-054 | `src/primitives/identifiers/namespace.rs` | verbatim declaration |
| FC-055 | `src/primitives/identifiers/parsing.rs` | verbatim declaration |
| FC-056 | `src/primitives/identifiers/validation.rs` | verbatim declaration |
| FC-057 | `src/primitives/identifiers/generation.rs` | verbatim declaration |
| FC-058 | `src/primitives/versions/representation.rs` | verbatim declaration |
| FC-059 | `src/primitives/versions/comparison.rs` | verbatim declaration |
| FC-060 | `src/primitives/versions/progression.rs` | verbatim declaration |
| FC-061 | `src/primitives/sequences/representation.rs` | verbatim declaration |
| FC-062 | `src/primitives/sequences/progression.rs` | verbatim declaration |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | verbatim declaration |
| FC-064 | `src/primitives/ranges/bounds.rs` | verbatim declaration |
| FC-065 | `src/primitives/ranges/intervals.rs` | verbatim declaration |
| FC-066 | `src/primitives/values/comparison.rs` | verbatim declaration |
| FC-067 | `src/primitives/values/presence.rs` | verbatim declaration |
| FC-068 | `src/primitives/values/typed_value.rs` | verbatim declaration |
| FC-069 | `src/accumulation/sum.rs` | verbatim declaration |
| FC-070 | `src/accumulation/incremental.rs` | verbatim declaration |
| FC-071 | `src/accumulation/keyed.rs` | verbatim declaration |
| FC-072 | `src/accumulation/merge.rs` | verbatim declaration |
| FC-073 | `src/accumulation/ordered.rs` | verbatim declaration |
| FC-074 | `src/accumulation/signed_movement.rs` | verbatim declaration |
| FC-075 | `src/temporal/civil_date.rs` | verbatim declaration |
| FC-076 | `src/temporal/instant.rs` | verbatim declaration |
| FC-077 | `src/temporal/duration.rs` | verbatim declaration |
| FC-078 | `src/temporal/offset.rs` | verbatim declaration |
| FC-079 | `src/temporal/interval.rs` | verbatim declaration |
| FC-080 | `src/temporal/parsing.rs` | verbatim declaration |
| FC-081 | `src/temporal/clocks/contract.rs` | verbatim declaration |
| FC-082 | `src/temporal/clocks/supplied.rs` | verbatim declaration |
| FC-083 | `src/temporal/clocks/system.rs` | verbatim declaration |
| FC-084 | `src/cryptography/digest/algorithm.rs` | verbatim declaration |
| FC-085 | `src/cryptography/digest/representation.rs` | verbatim declaration |
| FC-086 | `src/cryptography/digest/validation.rs` | verbatim declaration |
| FC-087 | `src/cryptography/hashing/sha256.rs` | verbatim declaration |
| FC-088 | `src/cryptography/hashing/streaming.rs` | verbatim declaration |
| FC-089 | `src/cryptography/hashing/verification.rs` | verbatim declaration |
| FC-090 | `src/encoding/binary/base64.rs` | verbatim declaration |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | verbatim declaration |
| FC-092 | `src/encoding/canonical/decimal.rs` | verbatim declaration |
| FC-093 | `src/encoding/canonical/integer.rs` | verbatim declaration |
| FC-094 | `src/encoding/canonical/ordering.rs` | verbatim declaration |
| FC-095 | `src/encoding/canonical/text.rs` | verbatim declaration |
| FC-096 | `src/encoding/structured/extraction.rs` | verbatim declaration |
| FC-097 | `src/encoding/structured/presence.rs` | verbatim declaration |
| FC-098 | `src/encoding/structured/validation.rs` | verbatim declaration |
| FC-099 | `src/validation/numeric.rs` | verbatim declaration |
| FC-100 | `src/validation/presence.rs` | verbatim declaration |
| FC-101 | `src/validation/range.rs` | verbatim declaration |
| FC-102 | `src/validation/resource_budget.rs` | verbatim declaration |
| FC-103 | `src/validation/text.rs` | verbatim declaration |
| FC-104 | `src/compatibility/deprecated_exports.rs` | verbatim declaration |
| FC-105 | `src/compatibility/legacy_decimal.rs` | verbatim declaration |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | verbatim declaration |
| FC-107 | `src/compatibility/legacy_identifier.rs` | verbatim declaration |
| FC-108 | `src/compatibility/legacy_payload.rs` | verbatim declaration |
| FC-109 | `src/compatibility/legacy_rounding.rs` | verbatim declaration |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | verbatim declaration |
| FC-111 | `src/accumulation/mod.rs` | verbatim declaration |
| FC-112 | `src/compatibility/mod.rs` | verbatim declaration |
| FC-113 | `src/cryptography/digest/mod.rs` | verbatim declaration |
| FC-114 | `src/cryptography/hashing/mod.rs` | verbatim declaration |
| FC-115 | `src/cryptography/mod.rs` | verbatim declaration |
| FC-116 | `src/encoding/binary/mod.rs` | verbatim declaration |
| FC-117 | `src/encoding/canonical/mod.rs` | verbatim declaration |
| FC-118 | `src/encoding/mod.rs` | verbatim declaration |
| FC-119 | `src/encoding/structured/mod.rs` | verbatim declaration |
| FC-120 | `src/errors/mod.rs` | verbatim declaration |
| FC-121 | `src/foundation/mod.rs` | verbatim declaration |
| FC-122 | `src/monetary/allocation/mod.rs` | verbatim declaration |
| FC-123 | `src/monetary/arithmetic/mod.rs` | verbatim declaration |
| FC-124 | `src/monetary/conversion/mod.rs` | verbatim declaration |
| FC-125 | `src/monetary/mod.rs` | verbatim declaration |
| FC-126 | `src/monetary/representation/mod.rs` | verbatim declaration |
| FC-127 | `src/monetary/validation/mod.rs` | verbatim declaration |
| FC-128 | `src/numeric/approximation/mod.rs` | verbatim declaration |
| FC-129 | `src/numeric/decimal/mod.rs` | verbatim declaration |
| FC-130 | `src/numeric/fractions/mod.rs` | verbatim declaration |
| FC-131 | `src/numeric/integer/mod.rs` | verbatim declaration |
| FC-132 | `src/numeric/mod.rs` | verbatim declaration |
| FC-133 | `src/numeric/precision/mod.rs` | verbatim declaration |
| FC-134 | `src/numeric/rounding/mod.rs` | verbatim declaration |
| FC-135 | `src/primitives/identifiers/mod.rs` | verbatim declaration |
| FC-136 | `src/primitives/mod.rs` | verbatim declaration |
| FC-137 | `src/primitives/ranges/mod.rs` | verbatim declaration |
| FC-138 | `src/primitives/sequences/mod.rs` | verbatim declaration |
| FC-139 | `src/primitives/values/mod.rs` | verbatim declaration |
| FC-140 | `src/primitives/versions/mod.rs` | verbatim declaration |
| FC-141 | `src/temporal/clocks/mod.rs` | verbatim declaration |
| FC-142 | `src/temporal/mod.rs` | verbatim declaration |
| FC-143 | `src/validation/mod.rs` | verbatim declaration |
| FC-144 | `src/clock.rs` | verbatim declaration |
| FC-145 | `src/currencies.rs` | verbatim declaration |
| FC-146 | `src/iso_currencies.rs` | verbatim declaration |
| FC-147 | `src/dates.rs` | verbatim declaration |
| FC-148 | `src/document_money.rs` | verbatim declaration |
| FC-149 | `src/fx.rs` | verbatim declaration |
| FC-150 | `src/hash.rs` | verbatim declaration |
| FC-151 | `src/ids.rs` | verbatim declaration |
| FC-152 | `src/ledger.rs` | verbatim declaration |
| FC-153 | `src/money.rs` | verbatim declaration |
| FC-154 | `src/normal.rs` | verbatim declaration |
| FC-155 | `src/numbers.rs` | verbatim declaration |
| FC-156 | `src/lib.rs` | verbatim declaration |
| FC-157 | `src/currency/compatibility/legacy.rs` | verbatim declaration |
| FC-158 | `src/currency/compatibility/mod.rs` | verbatim declaration |
| FC-159 | `src/currency/conversion/mod.rs` | verbatim declaration |
| FC-160 | `src/currency/conversion/rates.rs` | verbatim declaration |
| FC-161 | `src/currency/conversion/redenomination.rs` | verbatim declaration |
| FC-162 | `src/currency/conversion/rounding.rs` | verbatim declaration |
| FC-163 | `src/currency/denomination/mod.rs` | verbatim declaration |
| FC-164 | `src/currency/denomination/subdivision.rs` | verbatim declaration |
| FC-165 | `src/currency/identity/mod.rs` | verbatim declaration |
| FC-166 | `src/currency/identity/registry.rs` | verbatim declaration |
| FC-167 | `src/currency/mod.rs` | verbatim declaration |
| FC-168 | `src/units/conversion/affine.rs` | verbatim declaration |
| FC-169 | `src/units/conversion/contextual.rs` | verbatim declaration |
| FC-170 | `src/units/conversion/linear.rs` | verbatim declaration |
| FC-171 | `src/units/conversion/mod.rs` | verbatim declaration |
| FC-172 | `src/units/dimensions/algebra.rs` | verbatim declaration |
| FC-173 | `src/units/dimensions/mod.rs` | verbatim declaration |
| FC-174 | `src/units/identity/mod.rs` | verbatim declaration |
| FC-175 | `src/units/identity/registry.rs` | verbatim declaration |
| FC-176 | `src/units/mod.rs` | verbatim declaration |
| FC-177 | `src/units/quantities/allocation.rs` | verbatim declaration |
| FC-178 | `src/units/quantities/mod.rs` | verbatim declaration |
| FC-179 | `src/calendar/business/adjustment.rs` | verbatim declaration |
| FC-180 | `src/calendar/business/editions.rs` | verbatim declaration |
| FC-181 | `src/calendar/business/mod.rs` | verbatim declaration |
| FC-182 | `src/calendar/civil/mod.rs` | verbatim declaration |
| FC-183 | `src/calendar/civil/validation.rs` | verbatim declaration |
| FC-184 | `src/calendar/compatibility/legacy.rs` | verbatim declaration |
| FC-185 | `src/calendar/compatibility/mod.rs` | verbatim declaration |
| FC-186 | `src/calendar/day_count/conventions.rs` | verbatim declaration |
| FC-187 | `src/calendar/day_count/mod.rs` | verbatim declaration |
| FC-188 | `src/calendar/intervals/boundaries.rs` | verbatim declaration |
| FC-189 | `src/calendar/intervals/mod.rs` | verbatim declaration |
| FC-190 | `src/calendar/mod.rs` | verbatim declaration |
| FC-191 | `src/calendar/temporal/mod.rs` | verbatim declaration |
| FC-192 | `src/calendar/temporal/zones.rs` | verbatim declaration |
| FC-193 | `src/jurisdiction/applicability/context.rs` | verbatim declaration |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | verbatim declaration |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | verbatim declaration |
| FC-196 | `src/jurisdiction/authority/mod.rs` | verbatim declaration |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | verbatim declaration |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | verbatim declaration |
| FC-199 | `src/jurisdiction/identity/authority.rs` | verbatim declaration |
| FC-200 | `src/jurisdiction/identity/mod.rs` | verbatim declaration |
| FC-201 | `src/jurisdiction/mod.rs` | verbatim declaration |
| FC-202 | `src/jurisdiction/registry/mod.rs` | verbatim declaration |
| FC-203 | `src/jurisdiction/registry/validation.rs` | verbatim declaration |
| FC-204 | `src/jurisdiction/territory/mod.rs` | verbatim declaration |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | verbatim declaration |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | verbatim declaration |
| FC-207 | `src/jurisdiction/validity/mod.rs` | verbatim declaration |
| FC-208 | `src/classification/codes/mod.rs` | verbatim declaration |
| FC-209 | `src/classification/codes/validation.rs` | verbatim declaration |
| FC-210 | `src/classification/concepts/hierarchy.rs` | verbatim declaration |
| FC-211 | `src/classification/concepts/mod.rs` | verbatim declaration |
| FC-212 | `src/classification/extensions/mod.rs` | verbatim declaration |
| FC-213 | `src/classification/extensions/namespaces.rs` | verbatim declaration |
| FC-214 | `src/classification/history/mod.rs` | verbatim declaration |
| FC-215 | `src/classification/history/retirement.rs` | verbatim declaration |
| FC-216 | `src/classification/labels/localisation.rs` | verbatim declaration |
| FC-217 | `src/classification/labels/mod.rs` | verbatim declaration |
| FC-218 | `src/classification/mappings/crosswalk.rs` | verbatim declaration |
| FC-219 | `src/classification/mappings/mod.rs` | verbatim declaration |
| FC-220 | `src/classification/mod.rs` | verbatim declaration |
| FC-221 | `src/classification/schemes/identity.rs` | verbatim declaration |
| FC-222 | `src/classification/schemes/mod.rs` | verbatim declaration |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | verbatim declaration |
| FC-224 | `src/standards/adoption/mod.rs` | verbatim declaration |
| FC-225 | `src/standards/editions/mod.rs` | verbatim declaration |
| FC-226 | `src/standards/editions/validity.rs` | verbatim declaration |
| FC-227 | `src/standards/identity/issuers.rs` | verbatim declaration |
| FC-228 | `src/standards/identity/mod.rs` | verbatim declaration |
| FC-229 | `src/standards/mod.rs` | verbatim declaration |
| FC-230 | `src/standards/policy/evidence.rs` | verbatim declaration |
| FC-231 | `src/standards/policy/mod.rs` | verbatim declaration |
| FC-232 | `src/standards/provisions/mod.rs` | verbatim declaration |
| FC-233 | `src/standards/provisions/references.rs` | verbatim declaration |
| FC-234 | `src/standards/registry/mod.rs` | verbatim declaration |
| FC-235 | `src/standards/registry/validation.rs` | verbatim declaration |
| FC-236 | `src/standards/relationships/mod.rs` | verbatim declaration |
| FC-237 | `src/standards/relationships/supersession.rs` | verbatim declaration |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | verbatim declaration |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | verbatim declaration |
| FC-240 | `src/internationalisation/currency/mod.rs` | verbatim declaration |
| FC-241 | `src/internationalisation/currency/presentation.rs` | verbatim declaration |
| FC-242 | `src/internationalisation/dates/mod.rs` | verbatim declaration |
| FC-243 | `src/internationalisation/dates/presentation.rs` | verbatim declaration |
| FC-244 | `src/internationalisation/locale/identity.rs` | verbatim declaration |
| FC-245 | `src/internationalisation/locale/mod.rs` | verbatim declaration |
| FC-246 | `src/internationalisation/mod.rs` | verbatim declaration |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | verbatim declaration |
| FC-248 | `src/internationalisation/numbers/mod.rs` | verbatim declaration |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | verbatim declaration |
| FC-250 | `src/internationalisation/text/direction.rs` | verbatim declaration |
| FC-251 | `src/internationalisation/text/messages.rs` | verbatim declaration |
| FC-252 | `src/internationalisation/text/mod.rs` | verbatim declaration |
| FC-253 | `src/commodities/delivery/mod.rs` | verbatim declaration |
| FC-254 | `src/commodities/delivery/reference.rs` | verbatim declaration |
| FC-255 | `src/commodities/grades/mod.rs` | verbatim declaration |
| FC-256 | `src/commodities/grades/specifications.rs` | verbatim declaration |
| FC-257 | `src/commodities/history/mapping.rs` | verbatim declaration |
| FC-258 | `src/commodities/history/mod.rs` | verbatim declaration |
| FC-259 | `src/commodities/identity/mod.rs` | verbatim declaration |
| FC-260 | `src/commodities/identity/registry.rs` | verbatim declaration |
| FC-261 | `src/commodities/mod.rs` | verbatim declaration |
| FC-262 | `src/commodities/pricing/mod.rs` | verbatim declaration |
| FC-263 | `src/commodities/pricing/reference.rs` | verbatim declaration |
| FC-264 | `src/commodities/quality/evidence.rs` | verbatim declaration |
| FC-265 | `src/commodities/quality/mod.rs` | verbatim declaration |
| FC-266 | `src/commodities/quantity/basis.rs` | verbatim declaration |
| FC-267 | `src/commodities/quantity/mod.rs` | verbatim declaration |
| FC-268 | `src/contracts/amendments/lineage.rs` | verbatim declaration |
| FC-269 | `src/contracts/amendments/mod.rs` | verbatim declaration |
| FC-270 | `src/contracts/evidence/mod.rs` | verbatim declaration |
| FC-271 | `src/contracts/evidence/validation.rs` | verbatim declaration |
| FC-272 | `src/contracts/identity/mod.rs` | verbatim declaration |
| FC-273 | `src/contracts/identity/revisions.rs` | verbatim declaration |
| FC-274 | `src/contracts/mod.rs` | verbatim declaration |
| FC-275 | `src/contracts/terms/consideration.rs` | verbatim declaration |
| FC-276 | `src/contracts/terms/contingencies.rs` | verbatim declaration |
| FC-277 | `src/contracts/terms/mod.rs` | verbatim declaration |
| FC-278 | `src/contracts/terms/rights.rs` | verbatim declaration |
| FC-279 | `src/contracts/terms/schedules.rs` | verbatim declaration |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | verbatim declaration |
| FC-281 | `src/financial_instruments/classification/mod.rs` | verbatim declaration |
| FC-282 | `src/financial_instruments/history/mod.rs` | verbatim declaration |
| FC-283 | `src/financial_instruments/history/revisions.rs` | verbatim declaration |
| FC-284 | `src/financial_instruments/identity/mod.rs` | verbatim declaration |
| FC-285 | `src/financial_instruments/identity/registry.rs` | verbatim declaration |
| FC-286 | `src/financial_instruments/mod.rs` | verbatim declaration |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | verbatim declaration |
| FC-288 | `src/financial_instruments/terms/collective.rs` | verbatim declaration |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | verbatim declaration |
| FC-290 | `src/financial_instruments/terms/debt.rs` | verbatim declaration |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | verbatim declaration |
| FC-292 | `src/financial_instruments/terms/equity.rs` | verbatim declaration |
| FC-293 | `src/financial_instruments/terms/mod.rs` | verbatim declaration |
| FC-294 | `src/economic_events/effects/mod.rs` | verbatim declaration |
| FC-295 | `src/economic_events/effects/references.rs` | verbatim declaration |
| FC-296 | `src/economic_events/evidence/mod.rs` | verbatim declaration |
| FC-297 | `src/economic_events/evidence/provenance.rs` | verbatim declaration |
| FC-298 | `src/economic_events/facts/mod.rs` | verbatim declaration |
| FC-299 | `src/economic_events/facts/resources.rs` | verbatim declaration |
| FC-300 | `src/economic_events/identity/mod.rs` | verbatim declaration |
| FC-301 | `src/economic_events/identity/occurrence.rs` | verbatim declaration |
| FC-302 | `src/economic_events/mod.rs` | verbatim declaration |
| FC-303 | `src/economic_events/relationships/causality.rs` | verbatim declaration |
| FC-304 | `src/economic_events/relationships/mod.rs` | verbatim declaration |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | verbatim declaration |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | verbatim declaration |
| FC-307 | `src/economic_events/temporal/mod.rs` | verbatim declaration |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | verbatim declaration |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | verbatim declaration |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | verbatim declaration |
| FC-311 | `src/financial_math/curves/interpolation.rs` | verbatim declaration |
| FC-312 | `src/financial_math/curves/mod.rs` | verbatim declaration |
| FC-313 | `src/financial_math/mod.rs` | verbatim declaration |
| FC-314 | `src/financial_math/rates/conventions.rs` | verbatim declaration |
| FC-315 | `src/financial_math/rates/mod.rs` | verbatim declaration |
| FC-316 | `src/financial_math/results/mod.rs` | verbatim declaration |
| FC-317 | `src/financial_math/results/quantisation.rs` | verbatim declaration |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | verbatim declaration |
| FC-319 | `src/financial_math/schedules/mod.rs` | verbatim declaration |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | verbatim declaration |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | verbatim declaration |
| FC-322 | `src/financial_math/solvers/irr.rs` | verbatim declaration |
| FC-323 | `src/financial_math/solvers/mod.rs` | verbatim declaration |
| FC-324 | `src/financial_math/time_value/discounting.rs` | verbatim declaration |
| FC-325 | `src/financial_math/time_value/mod.rs` | verbatim declaration |
| FC-326 | `src/statistics/aggregation/mod.rs` | verbatim declaration |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | verbatim declaration |
| FC-328 | `src/statistics/descriptive/mod.rs` | verbatim declaration |
| FC-329 | `src/statistics/descriptive/moments.rs` | verbatim declaration |
| FC-330 | `src/statistics/distributions/continuous.rs` | verbatim declaration |
| FC-331 | `src/statistics/distributions/discrete.rs` | verbatim declaration |
| FC-332 | `src/statistics/distributions/mod.rs` | verbatim declaration |
| FC-333 | `src/statistics/estimation/mod.rs` | verbatim declaration |
| FC-334 | `src/statistics/estimation/regression.rs` | verbatim declaration |
| FC-335 | `src/statistics/forecasting/mod.rs` | verbatim declaration |
| FC-336 | `src/statistics/forecasting/time_series.rs` | verbatim declaration |
| FC-337 | `src/statistics/mod.rs` | verbatim declaration |
| FC-338 | `src/statistics/probability/mod.rs` | verbatim declaration |
| FC-339 | `src/statistics/probability/weights.rs` | verbatim declaration |
| FC-340 | `src/statistics/ranking/mod.rs` | verbatim declaration |
| FC-341 | `src/statistics/ranking/quantiles.rs` | verbatim declaration |
| FC-342 | `src/statistics/sampling/mod.rs` | verbatim declaration |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | verbatim declaration |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | verbatim declaration |
| FC-345 | `src/statistics/uncertainty/mod.rs` | verbatim declaration |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | verbatim declaration |
| FC-347 | `src/actuarial/annuities/mod.rs` | verbatim declaration |
| FC-348 | `src/actuarial/assumptions/editions.rs` | verbatim declaration |
| FC-349 | `src/actuarial/assumptions/mod.rs` | verbatim declaration |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | verbatim declaration |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | verbatim declaration |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | verbatim declaration |
| FC-353 | `src/actuarial/experience/mod.rs` | verbatim declaration |
| FC-354 | `src/actuarial/life_tables/mod.rs` | verbatim declaration |
| FC-355 | `src/actuarial/life_tables/validation.rs` | verbatim declaration |
| FC-356 | `src/actuarial/mod.rs` | verbatim declaration |
| FC-357 | `src/actuarial/models/mod.rs` | verbatim declaration |
| FC-358 | `src/actuarial/models/projection.rs` | verbatim declaration |
| FC-359 | `src/actuarial/results/assurance.rs` | verbatim declaration |
| FC-360 | `src/actuarial/results/mod.rs` | verbatim declaration |
| FC-361 | `src/actuarial/survival/mod.rs` | verbatim declaration |
| FC-362 | `src/actuarial/survival/transitions.rs` | verbatim declaration |
| FC-363 | `src/market_data/curves/mod.rs` | verbatim declaration |
| FC-364 | `src/market_data/curves/observations.rs` | verbatim declaration |
| FC-365 | `src/market_data/datasets/mod.rs` | verbatim declaration |
| FC-366 | `src/market_data/datasets/portability.rs` | verbatim declaration |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | verbatim declaration |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | verbatim declaration |
| FC-369 | `src/market_data/mod.rs` | verbatim declaration |
| FC-370 | `src/market_data/observations/identity.rs` | verbatim declaration |
| FC-371 | `src/market_data/observations/mod.rs` | verbatim declaration |
| FC-372 | `src/market_data/observations/time.rs` | verbatim declaration |
| FC-373 | `src/market_data/quality/eligibility.rs` | verbatim declaration |
| FC-374 | `src/market_data/quality/mod.rs` | verbatim declaration |
| FC-375 | `src/market_data/quotes/mod.rs` | verbatim declaration |
| FC-376 | `src/market_data/quotes/normalisation.rs` | verbatim declaration |
| FC-377 | `src/market_data/selection/evidence.rs` | verbatim declaration |
| FC-378 | `src/market_data/selection/mod.rs` | verbatim declaration |
| FC-379 | `src/market_data/series/mod.rs` | verbatim declaration |
| FC-380 | `src/market_data/series/revisions.rs` | verbatim declaration |
| FC-381 | `src/valuation/approaches/cost.rs` | verbatim declaration |
| FC-382 | `src/valuation/approaches/income.rs` | verbatim declaration |
| FC-383 | `src/valuation/approaches/market.rs` | verbatim declaration |
| FC-384 | `src/valuation/approaches/mod.rs` | verbatim declaration |
| FC-385 | `src/valuation/history/mod.rs` | verbatim declaration |
| FC-386 | `src/valuation/history/reproduction.rs` | verbatim declaration |
| FC-387 | `src/valuation/inputs/evidence.rs` | verbatim declaration |
| FC-388 | `src/valuation/inputs/mod.rs` | verbatim declaration |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | verbatim declaration |
| FC-390 | `src/valuation/measurement/mod.rs` | verbatim declaration |
| FC-391 | `src/valuation/measurement/recoverable.rs` | verbatim declaration |
| FC-392 | `src/valuation/methods/mod.rs` | verbatim declaration |
| FC-393 | `src/valuation/methods/registry.rs` | verbatim declaration |
| FC-394 | `src/valuation/mod.rs` | verbatim declaration |
| FC-395 | `src/valuation/pricing/mod.rs` | verbatim declaration |
| FC-396 | `src/valuation/pricing/options.rs` | verbatim declaration |
| FC-397 | `src/valuation/results/mod.rs` | verbatim declaration |
| FC-398 | `src/valuation/results/quantisation.rs` | verbatim declaration |
| FC-399 | `src/valuation/uncertainty/mod.rs` | verbatim declaration |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | verbatim declaration |

### Corrective obligations (proposed, not admitted)

- FC-002: work package requires explicit grammar version, but parse_decimal lacks it. Bind grammar through an explicit immutable edition or a versioned fixed grammar contract; reject ambiguous syntax.
- FC-004: add_decimal covers addition only; subtraction, multiplication and exact division classification remain required. Do not treat this representative signature as complete.
- FC-018: Enclosure::new compares arbitrary decimals without a budget; require bounded validated inputs or explicit WorkBudget, preserving lower <= upper.
- FC-157: adapt_currency has snapshot but no explicit cutoff; require snapshot-bound cutoff or explicit cutoff; reused code without date must fail. Conversion remains delegated to FC-160.
- FC-209: validate_code takes SchemeEdition but no effective date; bind effective cutoff explicitly or in validated edition context, and reject retired codes at the requested date.

These are semantic gaps identified from existing work packages, not approved signature replacements. No new FC or graph edge. FZ-04 remains open; all G3 routes remain open.


## B400 - Shared type qualification

See CANONICAL-TYPE-RECONCILIATION.md B400 for five type invariants, five proposed interface corrections and cross-cutting construction rules. FC-178 and FC-338 remain assembly only; concrete type placement unresolved. FZ-04 remains open.


## B401 - Concrete placement and collective acceptance

CANONICAL-TYPE-RECONCILIATION.md B401 records two candidate value modules and twelve acceptance obligations. Owner review required before canonical file amendments; FZ-03 and FZ-04 remain open. No new canonical paths admitted.


## B402 — Owner decision package

See CANONICAL-DEPENDENCY-GRAPH-REASSESSMENT.md B402 for eight proposed amendments and a partial acyclic overlay. FZ-03–07 remain open; no approval inferred.


## B403 - Candidate binding review

Eight additional conditional responsibility routes screened in CANONICAL-DEPENDENCY-GRAPH-REASSESSMENT.md. Owner decision package remains pending; FZ-03 through FZ-07 remain open. No implementation admission.


## B404 — Allocation ownership

AM404-01 proposed in CANONICAL-TYPE-RECONCILIATION.md; 13776 exploratory rational model cases checked. FZ-03–07 remain open; no canonical admission.


## B405 — Exact allocation interface qualification (AM404-01 refinement)

FC-008 supplies Rational construction; FC-016 returns Quantized<Decimal> and FC-017 accepts Decimal as rounded input. Neither is sufficient as a mandatory arbitrary-rational quantum adapter. Keep these contracts unchanged; use exact Rational/BigInt operations for integer quantum counts and quota remainders. FC-016/017 remain conditional decimal adapter candidates, not required generic edges. FC-037 currently ranks ExactQuota into RecipientId; generic leaf must not import monetary types.

Proposed internal signature (unadmitted): `allocate_quanta(total: &Rational, quantum: &Rational, shares: &[NumericalWeightedShare], policy: &NumericalAllocationPolicy, budget: &mut WorkBudget) -> Result<NumericalAllocationResult, NumericError>`. New names are candidate local types, not approved public symbols. Stable keys are opaque canonical byte sequences ordered lexicographically unsigned, unique within request; adapters supply keys without consumer registration. Result keyed by canonical key order, exact shares and residual evidence. Reject nonintegral total/quantum, nonpositive quantum, negative weights, empty/all-zero weights and duplicate keys. Exact zero total with valid weights succeeds. No implicit normalization of invalid inputs.

Budget obligations: charge key bytes, validation, rational bit growth, quota arithmetic, sorting comparisons, output allocation and evidence construction before work; check cancellation at bounded work checkpoints. Use checked size arithmetic, fallible reservation, no authoritative partial result; budget consumption need not roll back on failure. No fixed recipient or magnitude limit. Remainder distribution is bounded by recipient count. Exact signed symmetry applies to largest remainder policy only; other policies require qualification.

Executed Python Fraction exploratory model: 6864 permutation cases across four rational quanta (1/3, 1/7, 1/20, 5/2), signed counts -5..5, three weights drawn from 0, 1/2, 2/3 excluding all-zero, all six permutations. Checked keyed permutation invariance, conservation, zero-weight exclusion and signed symmetry. Seven invalid-input cases rejected. Model uses Python string keys a/b/c (equivalent order for these ASCII keys), not full byte-key conformance. Budget/cancellation behaviour specified but not executed; no Rust compilation or repository refresh. No canonical IDs or edges admitted.


## B406 - Consolidated ballot

See COLLECTIVE-CONSISTENCY-DECISION-REGISTER.md B406 for nine pending decisions, three candidate paths and twenty canonical provider/adapter path checks. Exact rational operations and enclosure representation remain unresolved; no approval inferred. FZ-03 through FZ-07 remain open.


## B409 — Approval package

See COLLECTIVE-CONSISTENCY-DECISION-REGISTER.md B409 for the nine-row ballot plus separate conditional inventory decision, and explicit reconciliation of three stale historical statements. FZ-03–07 remain open. No owner approval inferred; no canonical admission. The B389 consolidated root design is a candidate, not the B243 archival draft and not a frozen release.


## B410 — Digest-bound candidate baseline

The following 17 consolidated design files were fingerprinted directly from B409 and are unchanged in B410. This is a candidate baseline, not a freeze or proof of semantic completeness.

| Path relative to Common | SHA-256 |
|---|---|
| `COMMON-DESIGN.md` | `f7212a7eac432fa849113bd48d8f79ae43fd01d85e4f1c7187c15fa914488ec1` |
| `actuarial/ACTUARIAL-DESIGN.md` | `de8f4a8f7fe1241aa29c510d71cd285cf6789123acc141846e3a06e73f48c791` |
| `calendar/CALENDAR-DESIGN.md` | `6606765a2347c15a6a402dde43c20240ae6ce913d19060aee5615b597ebaa166` |
| `classification/CLASSIFICATION-DESIGN.md` | `569af4f54c60b46aea3b43b9e78bdeef73d850ca6dd126b9d4c1f5a9996db8c9` |
| `commodities/COMMODITIES-DESIGN.md` | `2f561c859f1ca5fba843e2a4b471c683b521211b45604236c5ed2fce89583b8e` |
| `contracts/CONTRACTS-DESIGN.md` | `5a4c9b2b51bbee83af9c99a863eda519c3eec95fb3b2c64372a0ed8150840a39` |
| `currency/CURRENCY-DESIGN.md` | `408501078090b3ef718fcaaae8828dd18465b36a8ebdc789e1bbc42d38581f36` |
| `economic_events/ECONOMIC-EVENTS-DESIGN.md` | `e0fb5cbe463bb6490b4890da7b63200b1b768da31728be331b3787a1f1d58984` |
| `financial_instruments/FINANCIAL-INSTRUMENTS.md` | `47a8f3fbb760ec151c0beea720b63cdcfc90cf1acbe50a89915b94a040eb7c1c` |
| `financial_math/FINANCIAL-MATH-DESIGN.md` | `8cda915b4781a09577e6898dd3b7c2315f034ae98a6ddb1226e33a3fbb4d3e52` |
| `internationalisation/INTERNATIONALISATION-DESIGN.md` | `dc25d12962042d26ec484f4a662edd6ed2dfb35c891aefa24e4153b3f8a3150f` |
| `jurisdiction/JURISDICTION-DESIGN.md` | `22fc92c9e1b581e95d7696f8e68e063913c43661a6d82f27c595010ef3b95dec` |
| `market_data/MARKET-DATA-DESIGN.md` | `049321be800f9efe225340cd8fb79cc05382eb7a741da17dd761f099d61500a2` |
| `standards/STANDARDS-DESIGN.md` | `1e8d250ede30edb4848527511367ecbd980275fdb8541e168c9009b5816d0db7` |
| `statistics/STATISTICS-DESIGN.md` | `b15e51e72811f2eb1ea4d8bb110dcd9211e4c2324a6d2577b21d08c7141d22c2` |
| `units/UNITS-DESIGN.md` | `2a1ec6bbb9cbef1bd53364113eb8973d76b30e3eea7687bbc6f63c7edb7f2e69` |
| `valuation/VALUATION-DESIGN.md` | `612bd83f38ee47f04ad18b2d97c1039c1c07ad1d6ef38cf0194ad3853763c5e9` |

Numerical amendment draft is in NUMERICAL-MONETARY-SIGNATURE-RECONCILIATION.md B410. FC-018/021/023 lexical return-type impact assessed; FC-029 comparison and grammar type placement remain open. FZ-03–07 remain open. All 312 G3 routes and seven implementation gates remain open. No fresh repository inspection or Rust execution.


## B411 — remaining interface qualification

Four interface amendments documented in existing signature registers; three additional provider budget gaps identified (FC-166, FC-215, FC-221). No gate promoted: FZ03/04/05/06/07 remain open, FZ01/02/08 retained. B410 specialist design fingerprints unchanged. No fresh repository inspection, Rust compilation or executed conformance tests. Acceptance cases are specifications only. Next: resolve provider budget signatures and atomic approval baseline without repeating specialist consolidation.


## B412 — provider qualification evidence
Three original representative declarations inspected and budgeted replacements drafted in existing signature documents. Five assembly paths and four relevant provider routes confirmed against existing documents. FZ04 remains open: WorkBudget ownership/import and error mapping, exact symbol binding, compatibility compilation and approval are not established. FZ03/05/06/07 remain open; FZ01/02/08 unchanged. All seven implementation gates remain open. No source refresh or Rust execution.

## B413 budget qualification

See `CANONICAL-TYPE-RECONCILIATION.md`, B413. Parsed 349 FC entries; 131 mention WorkBudget. Resource failure preservation remains an interface approval obligation; FZ03/04/05/06/07 remain open. No compilation or fresh repository confirmation.


## B414 — Inventory coverage correction

All 400 representative FC entries now inventoried using both table and heading formats. {'explicit budget': 145, 'budget not explicit': 71, 'no Result declaration': 184} . See canonical type reconciliation for per-contract rows. FZ04 remains open: exact error ownership and approved replacement declarations not established. No new edges or contracts.


## B415 — Resource qualification

All 71 B414 unbudgeted fallible entries classified in CANONICAL-TYPE-RECONCILIATION.md: Budget required: 44, Conditional proof: 20, Bounded candidate: 7. These are proposed design dispositions, not proven exemptions. FZ04 remains open; all existing gates preserved. No fresh repository inspection or Rust execution.


## B416 — Resource amendment overlay

Consolidated 71 resource dispositions and compared B414 error tokens with B136 owner labels in SHARED-ERROR-PROPAGATION-QUALIFICATION.md. Existing signatures remain historical; overlay is proposed, no new FC or edges. Exact error definitions, exports and cost proofs remain open. No fresh repository inspection or Rust execution.


## B417 — Error placement qualification

Mapped all 27 error families to existing canonical path anchors in SHARED-ERROR-PROPAGATION-QUALIFICATION.md: seven dedicated error files, one existing MoneyError compatibility anchor, nineteen assembly-only namespace anchors with unresolved physical definitions. No new paths or edges admitted. FZ04 remains open; no fresh repository inspection or Rust compilation.


## B418 — Error placement

B418 proposes physical locations for all 19 unresolved error families. 27/27 placement proposals now exist; none of the new paths is admitted. FZ03/FZ04/FZ06 remain open; FZ05/FZ07 pending. Verify cross-candidate collisions, normative references and exact variants before freeze.


## B420 — Package precedence clause index (proposed NP-01 disposition)

Root-internal semantic components are the controlling default under retained ADR-003/R1. A specialist capability is not a Cargo package authorization. Historical standalone proposals, manifests and dependency diagrams are evidence or conditional alternatives only. Preserve capabilities and existing public compatibility; no new package, feature or dependency is admitted. Any future extraction requires explicit owner approval, dependency and feature resolution, compatibility evidence and a revised canonical register. This interpretation is proposed for ratification under AM402-08, not a new amendment.

The following index records every line matching the packaging search in the 17 B410-fingerprinted designs. Line numbers refer to those unchanged bytes. Matches include contextual mentions and are not all contradictions.

### `COMMON-DESIGN.md` — 22 matches

- L348: Specialist designs retain detailed capabilities; this table is a proposed ownership allocation, not a verified Cargo graph. Currency does not own approved Book rates (Banking); market observations are not accounting rate authority. Preserve ADR-012 exchange differences. Standards does not own recognition or compliance enforcement. Units does not own stock or costing. Contracts does not administer lifecycle. Financial instruments does not administer portfolios. Statistics does not own risk decisions. Valuation does not post adjustments. Actuarial does not administer insurance or pensions. Internationalisation does not alter stored values. No duplicate Money, pricing or statistical algorithms. Resolve ADR-003/R1 before independent Cargo packages; nested directories do not imply packages. Require acyclic dependencies and approved tooling classification. Root Common never imports consumers.
- L414: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L872: - Evidence: ADR-003 explicitly retains Money, identifiers and hashing in existing Common and rejects duplicate foundational crates. Proposed specialist Common designs require a boundary review, not automatic package creation.
- L1023: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L2933: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L3193: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.
- L4377: Standalone specification written: `specifications/CANONICAL-ENCODING.md`. It is a proposed new primitive encoding contract, not an approved historical format change.
- L4382: Proposed module declarations and semantic export rules; actual public symbols and legacy signatures require retained source evidence. Specialist modules remain provisional under ADR-003 and R1.
- L4844: Coverage: 156/487; 331 remaining. Standalone specifications written: EXACT-NUMERIC-SEMANTICS.md, MONETARY-SEMANTICS.md. Specification candidates are not counted as individually contracted files yet.
- L5209: Batch 21: FC-157–FC-192; 192/487 individually contracted; 295 pending. Three standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.
- L5814: Batch 22: FC-193–FC-252; 252/487 individually contracted; 235 pending. Four standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.
- L6379: Batch 23: FC-253–FC-308; 308/487 individually contracted; 179 pending. Four standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.
- L6924: Batch 24: FC-309–FC-362; 362/487 individually contracted; 125 pending. Three standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.
- L7309: Batch 25: FC-363–FC-400; 400/487 individually contracted; 87 pending. Two standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.
- L8187: FC-401–FC-487 complete the initial 487-path responsibility register. All 21 planned standalone Common specifications are now present. PORTABLE-CONFORMANCE.md follows the canonical inventory under conformance/, not specifications/. Supporting test, vector, benchmark and package contracts are design-only; no executable artifacts or tests created. Original specialist designs remain unavailable; final replacement blocked. Next: requirement traceability and dependency qualification.
- L8355: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L8390: FC-042–110 receive individual exposure and semantic interface boundaries in `assurance/PUBLIC-INTERFACE-CONTRACT.md`. Cumulative 110/487; 377 pending. No inventory change or new standalone document. Existing source signatures and original specialist designs remain unverified.
- L8451: Three standalone Common specifications added for classification crosswalks, standards adoption and market observation selection. Existing OVL/CO/DA/FC identifiers unchanged. Original specialist opening sections inspected at a8b5ac33941a5a008718c45c6771f0d78de503d3. No source changes, executable verification or D4 promotion.
- L8811: Fresh repository evidence: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`, blob `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters inspected. Historical consumer findings in that document refer to commit `c3c716a4e15742c6515d6124e49444ebec4bf312`; consumer source not freshly inspected. Preserve Accounting account roles and normal balances, Analytics metric semantics and domain-specific instrument and commodity meaning. The original standalone-crate proposal remains subject to collective root-module architecture approval.
- L9666: Root owns Money, generic arithmetic, identifiers, sequences, versions and hashes. Specialists own currency, units, calendar, statistics, financial mathematics and instrument vocabulary. Ledger Core owns journal invariants, commitment, posting and reversal; Ledger Services owns projections and verification; Accounting owns recognition and measurement policy; Calculations/Application own business orchestration; Database owns transaction atomicity; Identity, Access Control, Security, Offline Sync and Runtime retain their respective authority. No reverse consumer imports or cycles. Specialist package boundaries require ADR-003/R1 reconciliation; conceptual supply does not authorize edges.
- L9790: Each relationship requires an actual reusable contract and ADR-003/R1 verification. Do not admit new edges or Cargo packages. Keep consumer independence; named external owners are boundary evidence, not registrations. Preserve existing interfaces until approved migration. Distinguish generic statistical forecasting methods from business forecasting workflows. Distinguish generic contract terms from instrument-specific payoff semantics. Physical algorithm ownership remains pending inspection of existing Calculations and approval. No modifications to Accounting, Ledger Core or Rust source. Preserve FC-001–487 and all existing routes. All seven implementation gates remain open. No Rust tests executed. Next offset 54001.
- L9803: - Packaging: retain single vimbai_common as default pending owner approval; specialist modules logically isolated. Independent packages require measurable benefit, ADR-003/R1 reconciliation, xtask classification and cycle checks. No graph edges admitted.

### `actuarial/ACTUARIAL-DESIGN.md` — 8 matches

- L3: Batch 372. Archive-first consolidation; original repository feature confirmation pending. Controlling Common decisions supersede historical proposals below. ADR-003/R1 root-internal default; no package or dependency admission. Consumer-independent contracts, no consumer registry or domain imports. Safe Rust, exact Money, rational arithmetic and explicit bounded approximations; six-decimal journal interchange is not internal precision. No ambient clock, network, storage or scheduling. No arbitrary business caps; caller-supplied budgets and typed incomplete outcomes. Actuarial owns life-contingent and demographic models, assumption semantics, insurance loss and reserve mathematics and pension projections subject to approved specialist allocation. Statistics owns generic estimation and sampling; Financial Mathematics discounting; Calendar temporal conventions; Valuation measurement; Accounting recognition; Ledger Core commitment. Domain administration and regulatory policy external. Historical consumer examples are migration evidence, not provider readiness prerequisites.
- L225: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L290: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L450: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L488: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.
- L1231: Source: rust/crates/common/actuarial/ACTUARIAL-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, 124389 characters, next offset 15001. Historical audit ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3 is evidence, not a fresh source audit. Original proposed standalone package is subordinate to ADR-003/R1; root internal module remains default. No new edges or contracts admitted.
- L1482: Original section 68 proposed standalone Cargo.toml and directory layout; retained as historical capability inventory only, superseded by controlling root-internal default. Section 69 historical 12/15 design coverage is not current reconciliation status. Next source offset 120001. Seven Actuarial prerequisite routes remain open; no Rust tests or benchmarks run. Preserve 487 FC, 300 OVL, 20 CO, 36 DA, 126 G3 routes. Accounting and Ledger Core unchanged.
- L1493: Currency identifies denominations; Units measures quantities; Calendar defines temporal conventions; Financial Instruments defines instruments; Market Data represents observations; Financial Mathematics supplies financial arithmetic; Statistics supplies probability and statistical mathematics; Actuarial supplies contingent financial consequences; Valuation supplies economic measurement; Accounting owns recognition and reporting; Ledger Core owns authoritative recording. These are semantic boundaries, not dependency declarations. ADR003/R1 root-internal default supersedes the historical vimbai_actuarial standalone package proposal. No consumer registry, reverse domain dependency, book-specific workflow or mandatory external provider. Generic numerical algorithms and Money remain with approved owners. No implicit assumptions, clock, network, extrapolation or fabricated successful zero. Immutable snapshots, explicit uncertainty, bounded approximations, typed errors and configurable work budgets apply equally to individual and population-scale calculations.

### `calendar/CALENDAR-DESIGN.md` — 9 matches

- L7: The retained OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 G3 routes remain controlling. ADR-003/R1 govern package placement; retain root-internal modules by default. Historical standalone package proposals, directory trees and signatures are not approvals. Later reviewed recovery evidence supersedes historical inspection-status statements, not canonical contracts. Any unresolved conflict must be recorded at collective qualification rather than silently resolved by this document.
- L68: Original objectives: universality, precision, determinism, extensibility, historical integrity, offline-first, sovereignty, localisation, scalability, interoperability, security, resilience, concurrency, modularity, longevity, privacy, accessibility, safety. Calendar systems, holidays, business days, financial years, time zones and historical rules must not be hardcoded to consumers. Proposed vimbai_calendar package remains unapproved under ADR-003/R1.
- L108: Root owns generic exact temporal primitives, checked arithmetic, interval algebra, identity mechanisms and clock contracts. Calendar owns calendar-specific algorithms, interpretation, versioned zones, holidays and business day rules. Runtime owns operational scheduling. Avoid duplicate Gregorian algorithm, leap-year logic, interval algebra and clock implementation. Original root-to-Calendar migration dependency is not approved; ADR-003/R1 governs physical placement; no new graph edges. Jurisdiction references do not create a second jurisdiction authority. No consumer registration. Local resolution must distinguish unique, ambiguous and nonexistent; no silent choice. Working weeks supplied, not universally Saturday/Sunday. Candidate verification: 23/24/25-hour illustrative DST days, ambiguous and nonexistent local time, confirmed versus predicted observations, custom working week and joint calendars. No tests executed. Preserve existing canonical contracts and implementation gates. Owner approval and final signatures outstanding.
- L206: Generic namespace, clock, arithmetic, errors, integrity and resource contracts reused; Calendar owns temporal semantics and validated candidates, not persistent activation, networking or authorization. Package placement and signatures pending ADR-003/R1 and collective approval. No new graph edges or canonical contract edits. Accounting and Ledger Core untouched. Seven implementation gates remain open. No Rust tests executed.
- L270: External legacy migration and workspace verification do not waive independent facade compatibility or acyclic Common boundary checks. Jurisdiction and Currency/Units reconciliation are internal semantic contracts, not new Cargo edges. Original separate vimbai_calendar package and six-specialist tree are historical proposals; retain vimbai_common pending ADR-003/R1. Original historical audit status (Calendar directory absent at original baseline, partial Accounting and governance inspection, datasets not acquired, D4 not achieved) is not a fresh audit of current repository. Root owns exact generic temporal primitives, checked arithmetic and clock contracts; Calendar owns specialist interpretation, schedules and day fractions; Internationalisation generic locale; Jurisdiction identities; Financial Mathematics monetary models; Runtime execution; Accounting recognition; Ledger Core recording invariants. Physical ownership, signatures, precedence and owner approval pending. No new dependency edges, no implementation admission, no changes to Accounting or Ledger Core. All seven implementation gates remain open. Next: Jurisdiction original design at pinned commit.
- L300: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L460: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L791: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L826: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### `classification/CLASSIFICATION-DESIGN.md` — 3 matches

- L24: Rules and search require collective ownership decision, not silent admission. The original standalone crate proposal remains unapproved. No hardcoded scheme limits. Use explicit WorkBudget and deterministic ordering. Missing evidence never becomes a positive classification. Historical edition selection cannot silently substitute latest. Crosswalk weights do not authorize monetary allocation. Preserve source bytes and provenance; authentication, persistence and distribution external.
- L508: Fresh repository evidence: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`, blob `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters inspected. Historical consumer findings in that document refer to commit `c3c716a4e15742c6515d6124e49444ebec4bf312`; consumer source not freshly inspected. Preserve Accounting account roles and normal balances, Analytics metric semantics and domain-specific instrument and commodity meaning. The original standalone-crate proposal remains subject to collective root-module architecture approval.
- L565: Fresh repository evidence: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`, blob `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters inspected. Historical consumer findings in that document refer to commit `c3c716a4e15742c6515d6124e49444ebec4bf312`; consumer source not freshly inspected. Preserve Accounting account roles and normal balances, Analytics metric semantics and domain-specific instrument and commodity meaning. The original standalone-crate proposal remains subject to collective root-module architecture approval.

### `commodities/COMMODITIES-DESIGN.md` — 6 matches

- L3: Batch 300. Design only; collective freeze and implementation admission pending. Existing FC-253–267 and FC-449–451 remain controlling. Root-internal packaging preferred under ADR-003/R1; no new dependency edges. Original repository confirmation is incomplete; retained source evidence is not a full original document.
- L7: Commodity definitions, grades, specifications, contextual measurement bases, quality evidence and delivery/quotation reference semantics belong here. Catalogue owns commercial products; Inventory owns holdings; Units and root numeric contracts own arithmetic; Classification owns taxonomy; Market Data owns observations; Valuation owns measurement models; Contracts owns obligations; Accounting owns recognition; Ledger Core owns authoritative recording. No hardcoded consumers, reverse imports, storage, network, authorization, laboratory execution or logistics execution. Generic opaque references do not imply existence, authorization or fulfilment. Preserve XO-47 and OVL-055/107. Canonical file contracts take precedence over proposed historical directory layouts. No standalone package admission.
- L552: Existing FC identifiers and semantic dependencies remain unchanged. Bind identity, revision, typed quantity, exact arithmetic, provenance, classification and temporal references to approved providers before implementation. Root primitive layer cannot depend on specialists. Original proposed standalone package is not approved under ADR-003/R1; root-internal modules remain preferred pending collective decision. No new Cargo edges or physical file contracts admitted. Verify inventory consumers, quote and valuation integration, historical replay, registry authentication, resource bounds and independent conformance. All acceptance vectors are unexecuted. D4 remains unverified.
- L604: Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f, characters 1–15000 of 101925. Original historical baseline f54657152668fa897240979147a642a45b78ade8; absent-directory statements are historical. Standalone package remains unapproved.
- L611: Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f; source characters 15001–30000 of 101925. The original category tree is a logical coverage inventory, not an approved physical file tree. Preserve existing FC-253–267. No standalone package or dependency admission.
- L683: Evidence: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f, characters 90001–101925, end of file. All 58 numbered sections inspected across the reconciliation history. Historical repository status in section 58 is not current audit evidence. Original standalone package proposal remains subject to ADR003/R1; no package or edge admission.

### `contracts/CONTRACTS-DESIGN.md` — 3 matches

- L3: Batch 307. Design only; no implementation admission. Baseline archive 306; pinned repository 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Original design blob 295e61934bf3f6b7f895f89fda4acac56a06d970; full targeted confirmation pending. Existing OVL/CO/DA/FC registers and G3 routes remain controlling. OVL-033 and XO-57 remain open. Internal Common module is the default; separate package requires ADR-003/R1 approval.
- L411: Evidence: repository Benwellonedge28/Vimbai, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original rust/crates/common/contracts/CONTRACTS-DESIGN.md, blob 295e61934bf3f6b7f895f89fda4acac56a06d970, characters 1–15000 of 125993. Original audit commit c629ebf952b49db2e21caa0c94833d78f0afaafc is historical; its absent-directory and design-count statements are not current findings. Proposed standalone vimbai_contracts package remains subject to ADR003/R1. Existing canonical contracts and signatures govern.
- L692: Original feature confirmation complete. Individual authoritative consolidation ready for collective review, not frozen or implemented. Standalone package proposal remains unapproved; preserve root Common package and legacy source until approved migration. Collective provider binding, final interface qualification, licensing, physical placement, compiled verification and independent approval remain outstanding. No new canonical contracts, dependency edges, implementation admission, Accounting or Ledger Core changes. No tests or benchmarks executed. Next specialist: Economic Events, archive-first consolidation followed by targeted original feature confirmation.

### `currency/CURRENCY-DESIGN.md` — 8 matches

- L6: Currency owns versioned monetary-unit identity, denomination, precision metadata, lifecycle, redenomination relations and reference resolution. Root Money owns arithmetic; ADR-012 governs rate authority; Market Data owns observations. No new physical FX ownership decision. No posting, recognition, balances, wallets, payment execution, trading, geographic authority, generic classification, networking, storage, trust establishment or consumer registration. Generic interfaces accept supplied validated evidence; no reverse dependencies, book or subscription gates. ADR-003/R1 root-internal default; standalone package proposal not admitted. Logical inventory does not authorise new files.
- L56: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L195: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L401: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L433: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.
- L832: - Original independent vimbai_currency package proposal remains unapproved under ADR-003/R1; retain root package default pending owner decision. No consumer imports, registration or hardcoded consumer policies. No new graph edges or implementation admission.
- L898: - Original proposes common -> currency independent package, while master proposes root prerequisite for Currency. Proposed resolution: internal specialist by default; no new Cargo edges or workspace member. ADR-003/R1 approval required. Consumer inventory and migration remain external evidence, not prerequisite to generic interface design.
- L915: Original acceptance checklist, proposed local trace labels CUR-A01–20 (not canonical FC replacements): active ISO coverage; withdrawn ISO coverage; source-based completeness; historical identity; custom/non-ISO; digital/community; no silent defaults; single catalogue; no duplicate Money/FX; no Ledger Core duplication; authenticated updates; atomic activation/recovery; offline; concurrent access; historical precision/redenomination; consumer migration; historical readability; Safe Rust; per-file docs; workspace/integration tests. All are future acceptance criteria, not passed tests. Consumer migration and workspace integration belong to system assurance, not consumer-specific Common design. Currency owns monetary-unit reference semantics; adding definitions is a data operation. Independent package proposal remains subject to ADR-003/R1; no new edges. Original source records outstanding governance, datasets, file contracts and readiness. No implementation admission.

### `economic_events/ECONOMIC-EVENTS-DESIGN.md` — 3 matches

- L3: Batch 316. Consolidated design candidate; original full feature confirmation and collective freeze pending. Existing archive is primary baseline. No new contracts, dependency edges, or implementation admission. Root-internal semantic modules remain default under ADR-003/R1. Existing OVL, CO, DA, FC and G3 registers control; XO-56 / OVL-056 retained. No consumer registration or hardcoded consumer names in runtime semantics.
- L328: Source commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20cd9052b778ea455d540bd00769872ce47399e0, characters 1–15000 of 112942. Historical audit commit c46b748b2e433428bcc80b7a6454d3401802418d. Historical absent-directory and twelve-of-fifteen statements are not current inventory. Proposed standalone vimbai_economic_events package remains unapproved.
- L603: Repository Benwellonedge28/Vimbai, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; original path rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md, blob 20cd9052b778ea455d540bd00769872ce47399e0. Final read offset 105001 through end, total 112942 characters, sections 67–73. Combined B317–B324 source confirmation covers the complete document. Historical statements in sections 69–71 about missing directories, 13/15 design coverage and incomplete audits describe the original drafting context, not current repository status. Original standalone package proposal remains subject to ADR003/R1; no package or dependency admission.

### `financial_instruments/FINANCIAL-INSTRUMENTS.md` — 3 matches

- L3: Batch 325. Proposed design for collective review; original feature confirmation pending. No implementation admission. Existing OVL/CO/DA/FC registers, R1 and ADR-003 control. Root-internal semantic modules are the default pending package approval. No new dependency edges. Consumer independence is mandatory; consumer migration is external. XO-45 retains OVL-058, OVL-149, OVL-151 and LC-019/024/034. No Ledger Core amendment.
- L123: Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; source blob e72ed406ace20b4fbe4012841a8c694b2fe944f4; total 94495 characters. Historical source inspection e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c is evidence, not a fresh audit. Standalone package proposal and D4 target are not approvals. Preserve the root Common package pending collective packaging decision.
- L395: Financial Instruments owns identification, definition, classification evidence, instrument-specific contractual characteristics, rights and obligations, lifecycle metadata, immutable history, provenance, validation and versioned reference semantics. A supported instrument instance is a data operation; novel computational semantics require reviewed implementation in the appropriate owner. No arbitrary executable templates. No accounting recognition, posting, holdings, valuation, custody, payment execution, exchange or brokerage. Retain FC280–293 (nine functional and five assembly contracts), existing verification anchors and all canonical graph constraints. Original standalone package and directory proposals remain subordinate to collective packaging and interface binding. No new canonical contract, dependency edge, or implementation admission. All original sections inspected; specialist consolidation ready for collective review, not frozen. No Rust tests executed. Next specialist: Financial Mathematics, consolidate existing archive evidence first and use pinned repository for feature confirmation.

### `financial_math/FINANCIAL-MATH-DESIGN.md` — 8 matches

- L252: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L387: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L612: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L655: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.
- L909: Repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original path rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md, blob aaf25aab10e376d01c374a42d373fae98a836e86, total 112078 characters. Sections 1–3 and partial 4.1. Original historical audit commit 7b5bbffc4e7bee61ebca07a0147e31514d971de9. Historical absence of directory and standalone package proposal are not current findings or package approval.
- L940: All 18 original objectives retained: mathematical correctness, monetary correctness, determinism, precision, universality, extensibility, offline-first, sovereignty, scalability, transparency, historical integrity, security, modularity, interoperability, resilience, portability, Safe Rust, longevity. Support signed dated cash flows, savings, borrowing, contributions, financing, investment, Islamic contractual structures, hyperinflation and multi-currency inputs without hardcoded consumer types. Pension/insurance contingencies remain Actuarial. Financial Mathematics owns rate semantics, interest, discounting, annuity, amortisation and financial root-solving contracts; generic solvers remain approved numerical foundation, Money authoritative, Currency identity/minor units, Calendar date/day-count, Statistics probability/estimation, Actuarial survival, Financial Instruments contractual definitions. No standalone package approval. No mandatory external provider.
- L965: Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob aaf25aab10e376d01c374a42d373fae98a836e86. Sections 4.1 remainder, 4.2 and 5 partial. Original directory names are feature inventory, not admitted paths. No fresh consumer audit. Historical standalone package and dependency diagram are not binding. Retain root Common packaging default pending ADR003/R1. Never introduce reverse dependency from Common into Accounting, Valuation, Treasury, Investment or Ledger Core. Observed rates belong to Market Data; contract administration, lending, portfolio, treasury, risk, recognition, depreciation policy, tax, posting, security, persistence and execution remain external. No consumer registration. Resolve shared primitive cycles through approved architecture only.
- L1246: Source: repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md, blob aaf25aab10e376d01c374a42d373fae98a836e86, characters 105001–112078. Original sections 64–70 completed; all 112078 characters inspected across B334–341. Historical status and proposed standalone package are not current authority.

### `internationalisation/INTERNATIONALISATION-DESIGN.md` — 6 matches

- L241: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L341: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L473: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L509: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.
- L819: Source: Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc, total 87778 characters, next offset 15001. Sections 1–9 complete, section 10 partial. Original standalone vimbai_internationalisation proposal is subordinate to ADR-003/R1; no new package or edge admitted.
- L912: Original public surface repeats 37 logical modules; expose only approved canonical interfaces, not every implementation detail. Original illustrative DecimalPresentation carries canonical decimal string and optional minimum/maximum fractional digits; MonetaryPresentation carries amount, currency code, optional display name/symbol; LocaleContext carries locale and dataset version. Validate exact decimal syntax, precision bounds and compatible immutable editions; no competing Money or implicit rounding. These illustrations do not replace canonical signatures. Original serde-only standalone manifest is historical proposal, subordinate to ADR003/R1 internal packaging and dependency qualification; no new dependency admitted.

### `jurisdiction/JURISDICTION-DESIGN.md` — 4 matches

- L3: Status: consolidation candidate, not frozen or implementation-certified. Existing FC register and approved governance take precedence; no new Cargo edge or file admission. Root Common package retained pending ADR-003/R1. Source confirmation: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 0d6c56d878649ac717061b1866a3c49567cf1ccf, all 103860 characters inspected in B275–281. Existing archive is the primary baseline.
- L61: The following sections incorporate the existing recovery evidence into this standalone candidate. Historical proposed names are not admitted paths.
- L72: Proposed reconciliation: Jurisdiction owns identity, territory and authority reference definitions, historical relationships and legal-system metadata; root Common generic identifiers and temporal primitives; Calendar specialist interpretation; Currency monetary identity. Taxation owns tax calculations, Regulatory/Compliance obligation evaluation, Security/Access Control authorization, Accounting recognition, Ledger Core journal invariants. No consumer imports, registrations or hardcoded consumer lists. Original separate vimbai_jurisdiction package not approved; ADR-003/R1 collective decision pending. Ownership matrix continues next page. No new graph edges or canonical contract changes; all seven implementation gates remain open. No Rust tests or source changes. Candidate validation: overlapping functional scopes must not collapse into one country identity; competing claims remain attributed; private reference cannot assert public authority. Expected tests only.
- L98: Reuse root identity, namespace, revision, temporal and error contracts; generic classification graph/mapping algorithms belong to Classification, not duplicated. Relationship-specific constraints: reject containment cycles, allow legitimate reciprocal relationships. Geometry references and supplied spatial evidence do not imply a GIS engine or personal tracking. Candidate cases: code reuse across revisions, same territory with multiple functional authorities, expired treaty membership, overlapping claims with distinct sources, arbitrary-depth hierarchy under explicit resource budget, private namespace cannot overwrite public authority. No Rust tests executed. Package and signatures pending ADR-003/R1 and collective approval. Existing contracts and routes unchanged; Accounting and Ledger Core untouched. Next offset 30001.

### `market_data/MARKET-DATA-DESIGN.md` — 8 matches

- L6: CO-18 / DA-33; OVL-050/052/066/105/151/200; XO-52. Preserve FC-363–380 and all existing graph and gate statuses. Root-internal semantic module by default under ADR-003/R1; no new package or edge. Consumer-independent pure contracts: no registrations, book lists, acquisition, persistence, authentication, posting or commercial policy. Market Data owns observation identity, provenance, revision, quote semantics, eligibility and selection. Currency owns conversion, Calendar time, Units measurement, Financial Mathematics fitted curves, Statistics estimation, Valuation measurement; Banking approval under ADR-012 and Accounting translation policy are external. Runtime supplies budgets; no implicit clock or network. Safe Rust, exact Money, rational conversions, explicit bounded approximations and no new floating-point arithmetic under controlling Common policy. No implicit parity, zero, interpolation, freshness threshold or arrival-order winner. Preserve original source precision and immutable evidence; digest is not authentication. Explicit unavailable, stale, ambiguous, invalid and incomplete outcomes. Negative prices only under valid quote convention; FX strictly positive. Historical cutoff filters effective and knowledge times independently. No consumer migration prerequisite for independent provider readiness. Legacy evidence below is historical, not a current status override. All candidate signatures and prerequisites remain unadmitted.
- L796: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L921: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L1072: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L1111: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.
- L1399: Exchange rates, instrument prices, commodity prices, published central-bank rates, economic indicators including inflation, observed benchmarks and published yield curves. Support manual, delayed, estimated and independently verified observations with explicit status and evidence. Preserve what was known at decision time, subsequent corrections and original calculation references. Currency, Financial Instruments, Commodities, Units, Jurisdiction, Calendar, Classification and Standards retain their own reference semantics. Market Data owns observation identity, source metadata, quality, freshness and historical resolution; constructed curves, financial arithmetic, Money, fair value and accounting measurement remain outside. Original proposed vimbai_market_data package is conditional under ADR-003/R1. Historical directory absence is superseded by the pinned design presence, not evidence of implementation.
- L1681: 1 governance C; 2 consumer audit M; 3 identity P; 4 exact decimal/quote C; 5 currency pair C; 6 source/provider P; 7 market/venue P; 8 instrument observations P; 9 commodity observations P; 10 economic indicators P; 11 benchmark/curve P; 12 series P; 13 temporal/knowledge C; 14 revisions P; 15 streaming/recovery P (semantic only); 16 quality/freshness P; 17 multi-source P; 18 offline/manual P; 19 custom schemas P; 20 snapshots P; 21 database-neutral persistence P; 22 provenance/licensing P (evidence only); 23 security/trust C; 24 Accounting integration M; 25 Ledger Core non-duplication P; 26 Treasury migration M; 27 Investment integration M; 28 Valuation/calculation reconciliation C; 29 acyclic graph C; 30 individual file specifications P; 31 verification specifications P; 32 independent D4 F. Counts P20 C7 M4 F1. All remain subject to evidence and approval; no consumer registration. Historical section 68 proposed separate Cargo packages and section 69 9/15 design coverage are historical only; ADR-003/R1 root-internal default and current 17-document review scope control.
- L1701: Retain CO18, DA33, XO52, OVL050/052/066/105/151/200 and FC363–380. Functional contracts FC364 published curves, FC366 dataset portability, FC367 FX authority, FC370 observation identity, FC372 observation time, FC373 eligibility, FC376 quotation normalisation, FC377 selection evidence, FC380 series revisions; remaining nine assembly contracts retain existing dispositions. All ten prerequisite routes remain open. Root internal packaging under ADR-003/R1 controls; original vimbai_market_data package proposal is conditional. No new graph edge, public type or file contract admitted. Collective review must bind exact shared numeric and temporal types, opaque reference and evidence contracts, policy revision and budget semantics, verify acyclic dependencies and resolve candidate signatures. Currency conversion and ADR-012 authority, Calendar temporal primitives, Units quantity semantics, Financial Mathematics constructed curves, Statistics estimation, Valuation measurement and Accounting policy remain external. Ledger Core unchanged.

### `standards/STANDARDS-DESIGN.md` — 2 matches

- L705: Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed, characters 14001–29000 of 114009. The following is an additive semantic disposition, not approval of the original proposed separate package or physical source tree. Existing FC contracts take precedence.
- L809: Original 22 file contract headings: PURPOSE STATUS SCOPE NON_SCOPE PUBLIC_CONTRACTS DEPENDENCIES INVARIANTS DATA_MODEL ALGORITHMS NORMATIVE_SEMANTICS TEMPORAL_SEMANTICS ERROR_SEMANTICS SECURITY CONCURRENCY RESOURCE_MANAGEMENT PROVENANCE LICENSING INTEROPERABILITY COMPATIBILITY VERIFICATION ACCEPTANCE_CRITERIA FREEZE_CRITERIA. Preserve original 36 D4 criteria; consumer audit and integration/migration remain external evidence, independent D4 separate from design freeze. Original separate package proposal not approved. No new FCs, paths, edges or implementation admission. No tests executed. Remaining truncated source section, collective provider qualification, licensing and owner approval open.

### `statistics/STATISTICS-DESIGN.md` — 6 matches

- L3: Batch 342. Archive-first consolidation; original repository feature confirmation pending. Not frozen, implemented or D4-qualified. Controlling master registers and ADR-003/R1 prevail over historical proposals below. No new edges or signatures admitted. Historical consumer audits are migration evidence, not provider prerequisites. No consumer registry, reverse domain dependency, subscription gate or mandatory external service. Root-internal semantic modules remain default pending packaging approval.
- L261: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L406: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L612: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L653: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.
- L952: Evidence: repository Benwellonedge28/Vimbai, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original statistics/STATISTICS-DESIGN.md blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3, characters 1–15000 of 131287. Historical source audit commit cd3725ea420d7ba3d669d08861957dec7d56bc80; its 725-entry inspection and historical absence of statistics/ are not current tree assertions. Standalone vimbai_statistics remains a historical packaging proposal, not approved by this batch.

### `units/UNITS-DESIGN.md` — 7 matches

- L4: Design consolidation only. Source confirmation at 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 9d90742eb0d3b764136a062c43311490ec6462e2, 98095 characters, 52 sections, as recorded in the retained recovery evidence. This is not verbatim original recovery. The canonical FC/OVL/CO/DA registers and approved governance control conflicting historical proposals. ADR-003/R1 retain the root-internal default; no independent package, new file candidate or dependency edge is admitted. Earlier pending original-inspection statements are historical; the seven recovery digests record subsequent completion. All implementation gates and prerequisite routes remain open. Consumer migration is external to independent provider qualification. No hardcoded consumer identity, registration, book type or reverse dependency.
- L25: | 1–7 | Preserve universal systems and standards; proposed independent package remains subject to ADR-003 and collective dependency approval. |
- L199: Units owns physical/commercial quantity semantics, not monetary amounts, instrument terms, business activity, recognition or journal integrity. Original separate vimbai_units package and workspace registration remain proposals under ADR-003/R1; no new edges admitted. Preserve existing source until approved migration. Historical source audit was partial; original governance/work claim and file contracts outstanding. Consumer-specific integration remains external. Final signatures, physical ownership, normative precedence and owner approval pending. Preserve all canonical contracts/routes and seven open implementation gates. Next: Calendar original source offset 1.
- L293: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L392: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L590: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L622: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### `valuation/VALUATION-DESIGN.md` — 9 matches

- L6: Preserve FC-381–400, FC-467–469, XO-53, OVL-050/151 and all existing graph and gate statuses. Root-internal module default under ADR-003/R1. No new package or edge. Valuation owns measurement composition, method applicability, assumptions and evidence-bearing results. Market Data owns observations, Financial Mathematics discounting and generic solvers, Statistics estimation, Actuarial life-contingent models, Accounting recognition and measurement policy. Ledger Core untouched. No consumer registration, mandatory provider, network, clock, persistence, authorisation or posting. Safe Rust, exact Common Money, rational arithmetic where applicable, explicit bounded approximations; no new floating-point arithmetic under controlling Common policy. Missing input is not zero. Method editions, effective and knowledge cutoffs, input revisions, currency, unit, assumptions and precision must be explicit. Distinguish numerical enclosure, input uncertainty and model uncertainty. No unique quantised amount if certified enclosure spans different rounding outcomes. No automatic fair value from a quote, no automatic impairment posting, no universal default weights or model parameters. Historical evidence below is not a current status override. All candidate signatures and prerequisites remain unadmitted.
- L914: - ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- L1049: - **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- L1235: Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.
- L1276: All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.
- L1571: Source: pinned repository 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/valuation/VALUATION-DESIGN.md, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36, 131076 characters. Historical audit commit 2d4283792939acf402b082a0fed00fa8eceb96db. Original section 1 through partial section 4.1. Historical findings are not fresh implementation audits. Existing FC381–400 and FC467–469 control; no new contracts or edges. ADR-003/R1 controls packaging, not the original proposed vimbai_valuation package. Consumer-independent readiness is separate from migration.
- L1602: Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36. Sections 4.1 remainder through partial 6. Existing FC381–400 and FC467–469 control. Original tree is proposed, not admitted files or Cargo edges; ADR-003/R1 controls packaging.
- L1789: Source: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `3b1e0352940bf0e44552fb998ffdd1cf564eca36`, characters 120001–131076, EOF confirmed. All 74 original numbered sections have now been inspected across B363–B371. This is feature confirmation, not a fresh implementation audit. The original historical 10/15 progress and proposed package/tree are superseded by the current 17-document reconciliation inventory and ADR-003/R1 internal-module default; no package or edge is admitted.
- L1839: Original sections 70–74 retain institutional purpose, historical verification limitations and future architecture. Historical partial source audits remain migration evidence, not claims of current completeness. Original proposed `vimbai_valuation` standalone package is not approved. Valuation owns economic measurement under a specified basis, not observation acquisition, generic arithmetic, statistical estimation, actuarial projection, accounting recognition or ledger recording. Support offline mobile through distributed infrastructure using explicit budgets and generic consumer-independent contracts. No consumer registry, reverse dependency, mandatory provider or entitlement check.

Total 115 matching lines. Lexical scope only; implicit package assumptions, exact error variants and resource signature changes still require qualification. FZ03–07 remain open or pending. No fresh repository inspection or Rust execution.


## B421 — Foundational error variant qualification

Exact representative enum sets extracted from foundational signature reconciliation; six proposed typed resource wrappers, ResourceError unchanged, SequenceError canonical FC-063 placement identified. Recommend withdrawal of redundant B418 sequence error path on ratification; historical 37-candidate inventory retained (36 if withdrawal approved). Generic comparison and streaming finalization cost obligations refined. MoneyError and specialist exact variants remain open. No gate closure, new edge, repository refresh or Rust compilation.


## B422 — Specialist error qualification

All sixteen specialist designs inspected for explicit error vocabulary; 64 source lines indexed in SHARED-ERROR-PROPAGATION-QUALIFICATION.md. 16/16 yielded matching lines. Proposed typed resource overlay preserves semantic distinctions; exact enum layouts and mappings remain open. No new paths, edges or amendments admitted. FZ gates unchanged (3/8). No fresh repository audit or compilation.


## B424 — Specialist mapping qualification

518 distinct family-qualified historical labels mapped from 12 specialist designs into the existing shared-error qualification register. Four prose-only or incomplete inventories remain open. No canonical paths, candidate paths, amendments or edges admitted. No fresh repository inspection or Rust tests. FZ gates unchanged.


## B425 — Semantic coverage qualification

B425: Standards source contains 50 labels, 37 not in B424 register; Jurisdiction 41 named labels; Locale 16 prose meanings. Currency and Units grouped evidence retained. All 16 specialist families now have semantic coverage recorded, but exhaustive original label coverage for Currency and Units remains unverified. No new paths, edges, or contracts admitted; ten amendments pending, 37 candidates including one proposed withdrawal, 312 G3 routes and seven implementation gates remain open. No repository refresh or compiled verification. Freeze remains 3/8.
