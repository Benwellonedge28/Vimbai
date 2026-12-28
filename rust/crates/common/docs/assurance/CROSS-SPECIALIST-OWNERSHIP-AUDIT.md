# Batch 94 — Cross-specialist ownership audit

Proposed ownership dispositions, not approved package edges. All sixteen archived review documents checked for presence; this matrix synthesizes their boundaries, not a full clause audit.

| Capability | Sole semantic owner | Excluded competing responsibility | Acceptance gate |
|---|---|---|---|
| Currency identity and quantum | Currency | Money representation, FX observations | Unknown code never defaults to two decimals |
| Dimensional conversion | Units | Commodity grade and monetary conversion | Incompatible dimensions rejected |
| Time and day count | Calendar | Runtime scheduling, accounting close | Explicit convention and edition |
| Authority and territory | Jurisdiction | Tax rules and standards adoption | Conflicting claims retained |
| Scheme and crosswalk | Classification | Domain recognition and product semantics | Ambiguous mapping not silently selected |
| Edition and adoption | Standards | Compliance verdict and accounting policy | Catalogue presence not compliance |
| Commodity grade and identity | Commodities | Inventory and market price | Grade mismatch prevents substitution |
| Locale and presentation | Internationalisation | Wire canonical encoding and Money | Formatting never mutates value |
| Instrument terms and payoff semantics | Financial Instruments | Valuation and holdings | Unknown payoff rejected |
| General contractual terms | Contracts | Domain lifecycle and actual events | Amendment preserves prior revision |
| Occurrence evidence | Economic Events | Event bus and journal | Correlation not causation |
| Observation provenance | Market Data | Valuation and provider transport | Historical cutoff excludes later corrections |
| Measurement methodology | Valuation | Generic financial arithmetic and recognition | Missing inputs unavailable |
| Financial arithmetic and curve construction | Financial Mathematics | Market published curves and valuation policy | Multiple IRR roots explicit |
| General probability and estimation | Statistics | Actuarial models and valuation | Stable tail probability |
| Contingent financial models | Actuarial | Insurance administration and recognition | Missing mortality edition unavailable |

## Fresh source evidence
Pinned a8b5ac33941a5a008718c45c6771f0d78de503d3, rust/crates/common/src/normal.rs, blob 659c69aa78b9b26481d995fbf38203db360ca914. Full returned source inspected. Module documentation reports historical consolidation of three normal-distribution implementations; this is not independent verification of all consumers. Current module contains erf, norm_cdf, norm_pdf, d1_d2, black_scholes_call, black_scholes_put, payload_text. Proposed migration: Statistics owns probability functions; Valuation owns option measurement model and d1/d2 model-specific helpers; Financial Mathematics supplies discounting; Wire or approved payload boundary owns JSON field extraction. Preserve compatibility facade until all consumers migrate. Do not introduce reverse imports into facade providers.

norm_cdf uses 0.5*(1+erf(x/sqrt(2))); cancellation can erase small negative-tail probabilities. Existing tail test only asserts norm_cdf(-6)<1e-9, so zero would pass. Add relative-error tests at -10 (approximately 7.619853e-24), symmetry and monotonicity. d1_d2 divides by volatility*sqrt(years) without input validation; explicitly handle expiry and zero volatility by model limits, reject invalid negative time/volatility and nonpositive spot/strike where log model requires positivity. payload_text collapses absent and wrong-type fields into empty string; require typed decoding at authoritative boundary. Existing textbook and parity tests retained; no tests executed.

## Shared provider decisions pending approval
Money and generic checked arithmetic remain single providers; specialist packages must not depend on a facade that reexports them. Generic solvers and numerical resource contracts need explicit package placement before graph admission. Actuarial supplies contingent cash-flow estimates to Valuation via typed contracts; no reverse dependency. Market Data supplies published curves; Financial Mathematics constructs curves from explicit observations; Valuation selects measurement methodology. Accounting selects recognition policy; Ledger Core remains authoritative journal. No storage, transport, security or runtime engine duplicated in Common.

## Verification limits
Sixteen proposed owner rows are not proof of absence of duplicate implementations. Full symbol inventory, original clause mapping, consumer migration and executable conformance remain pending. No new FC or dependency edges admitted; no source changes. Next: canonical type and public interface reconciliation.


## B393 — Collective qualification: ownership baseline and status precedence

Archive B392 verified; all seventeen authoritative design paths present. The earlier B94 sixteen-owner matrix above is retained; Root Common is the seventeenth owner, responsible for generic exact numeric and monetary primitives, identifiers, canonical encoding and generic validation, not specialist semantic policy. This is a first collective screening, not a completed clause or symbol audit.

### Cross-specialist boundary decisions for qualification

| Boundary | Required separation | Remaining qualification |
|---|---|---|
| Money / Currency / Internationalisation | exact amount vs denomination metadata vs display | bind precision and parsing signatures |
| Units / Commodities | dimensional conversion vs material grade and composition | bind contextual conversion evidence; generic allocation candidate remains unadmitted |
| Calendar / Financial Mathematics | day-count fraction vs interest/discount formula | pin convention and edition |
| Jurisdiction / Standards / Classification | territory and authority vs framework edition/adoption vs scheme mapping | preserve conflicting claims and distinct identities |
| Contracts / Financial Instruments / Economic Events | obligation terms vs instrument-specific terms vs occurrence evidence | separate revisions, payoff descriptions and actual events |
| Market Data / Financial Mathematics / Valuation | published observations vs constructed curves and arithmetic vs measurement selection | bind observation cutoffs, curve inputs and uncertainty |
| Statistics / Actuarial / Valuation | general probability vs contingent cash flows vs economic measurement | bind model assumptions and approximation evidence |
| Root Common / all specialists | shared generic arithmetic, encoding and validation vs semantic policy | no reverse dependency or consumer registration |

These are restatements of existing ownership, not new edges or admitted files. Historical standalone Cargo proposals and consumer-specific integration roadmaps do not override ADR-003/R1 or CI-01–12. Historical opening status statements in consolidated designs (e.g. Internationalisation B382, Market Data B352, Valuation B362) still say source confirmation pending; read those as dated evidence, not current status. B392 records individual consolidation complete; collective qualification remains pending. Resolve document-level normative precedence in FZ-05 rather than silently deleting historical evidence.

### Verified design inventory (B392 bytes)

| Design | Characters | SHA-256 |
|---|---:|---|
| `COMMON-DESIGN.md` | 760193 | `f7212a7eac432fa849113bd48d8f79ae43fd01d85e4f1c7187c15fa914488ec1` |
| `actuarial/ACTUARIAL-DESIGN.md` | 159341 | `1dadb87b2760e9b87d013e97b4d94e072e702d52d19814039da703c04988af01` |
| `calendar/CALENDAR-DESIGN.md` | 131418 | `6606765a2347c15a6a402dde43c20240ae6ce913d19060aee5615b597ebaa166` |
| `classification/CLASSIFICATION-DESIGN.md` | 75215 | `569af4f54c60b46aea3b43b9e78bdeef73d850ca6dd126b9d4c1f5a9996db8c9` |
| `commodities/COMMODITIES-DESIGN.md` | 74020 | `2f561c859f1ca5fba843e2a4b471c683b521211b45604236c5ed2fce89583b8e` |
| `contracts/CONTRACTS-DESIGN.md` | 88634 | `5a4c9b2b51bbee83af9c99a863eda519c3eec95fb3b2c64372a0ed8150840a39` |
| `currency/CURRENCY-DESIGN.md` | 89930 | `408501078090b3ef718fcaaae8828dd18465b36a8ebdc789e1bbc42d38581f36` |
| `economic_events/ECONOMIC-EVENTS-DESIGN.md` | 73450 | `e0fb5cbe463bb6490b4890da7b63200b1b768da31728be331b3787a1f1d58984` |
| `financial_instruments/FINANCIAL-INSTRUMENTS.md` | 57396 | `47a8f3fbb760ec151c0beea720b63cdcfc90cf1acbe50a89915b94a040eb7c1c` |
| `financial_math/FINANCIAL-MATH-DESIGN.md` | 135680 | `5ef9f2bdd4b36b35e52cb81d6e3de6e1558d52baeef2ac8020b1c7470b2488b2` |
| `internationalisation/INTERNATIONALISATION-DESIGN.md` | 120265 | `dc25d12962042d26ec484f4a662edd6ed2dfb35c891aefa24e4153b3f8a3150f` |
| `jurisdiction/JURISDICTION-DESIGN.md` | 94506 | `22fc92c9e1b581e95d7696f8e68e063913c43661a6d82f27c595010ef3b95dec` |
| `market_data/MARKET-DATA-DESIGN.md` | 170029 | `049321be800f9efe225340cd8fb79cc05382eb7a741da17dd761f099d61500a2` |
| `standards/STANDARDS-DESIGN.md` | 75986 | `1e8d250ede30edb4848527511367ecbd980275fdb8541e168c9009b5816d0db7` |
| `statistics/STATISTICS-DESIGN.md` | 136641 | `5b8ef4afd92992d19df842363c94b6729f43b402b7b7a1c6b0689788449b9744` |
| `units/UNITS-DESIGN.md` | 78418 | `2a1ec6bbb9cbef1bd53364113eb8973d76b30e3eea7687bbc6f63c7edb7f2e69` |
| `valuation/VALUATION-DESIGN.md` | 195235 | `fa61634d8d062fe40abfd674aca7e9f50bf633edc6e9edb63bb911fc8d611841` |

### Graph replay

Reparsed the existing B118 edge register: 573 provisional edges, 487 nodes, dependency-first layers [144, 120, 97, 60, 35, 16, 9, 5, 1], no cycle in that register. This is not Cargo metadata or proof of actual imports. No new edges added. FZ-03 remains open pending detailed cross-specialist interface and candidate coverage checks; FZ-04–07 remain open. No repository fetch, Rust compilation or implementation admission in this batch. Accounting and Ledger Core unchanged.
