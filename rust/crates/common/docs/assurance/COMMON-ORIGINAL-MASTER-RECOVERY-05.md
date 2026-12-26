# Common original master recovery 05 — Batch 254

Source: rust/crates/common/COMMON-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Repository response offset 45001, next offset 54001, total 77963. Extracted requirements, not verbatim recovery.

## Source-derived ownership and exclusions
- Standards: IFRS, IFRS for SMEs, IPSAS, national and other approved frameworks; metadata only, not accounting recognition, compliance evaluation or computational workflow.
- Commodities: identifiers, grades, specifications, quality and measurement references; market observations, inventory and trading remain external.
- Contracts: terms, rights, obligations, effective dates, settlement descriptions; no workflow execution, disputes, revenue recognition or journal entries. Coordinate instrument-specific semantics with Financial Instruments.
- Economic Events: occurrence vocabulary and descriptions; no broker, queue, scheduling, recognition or recording.
- Financial Instruments: equity, debt, derivatives, loans, deposits and other instrument terms and cash-flow descriptions; no portfolio administration, origination, recognition or duplicated pricing.
- Financial Mathematics: discounting, compounding, annuities, interest transformations and cash-flow mathematics; one algorithm owner, reconcile existing Calculations implementations before relocation.
- Statistics: distributions, estimation, sampling, correlation, covariance; standard normal functions in normal.rs candidate for reconciliation; no risk policy, business forecasting workflow or actuarial assumptions.
- Market Data: observations, timestamps, provenance, quote conventions, quality, historical references; no external fetching or official rate selection.
- Valuation: reusable inputs, methods and results; Black–Scholes in normal.rs requires reconciliation with existing calculation engines; no accounting measurement policy or posting.
- Actuarial: survival, mortality, contingencies, present values and shared assumptions; reuse statistics and financial mathematics; no product administration or recognition.
- Internationalisation: locale, language, numbering and formatting metadata; no screens, translation services, user preferences or recognition. Display does not change canonical values.

## Original conceptual prerequisites (not approved imports)
| Specialist | Potential prerequisites |
|---|---|
| Currency | Root Common |
| Units | Root Common |
| Calendar | Root Common |
| Jurisdiction | Root Common |
| Classification | Root Common |
| Statistics | Root Common |
| Internationalisation | Root Common, Currency, Calendar |
| Standards | Root Common, Jurisdiction |
| Commodities | Units, Classification |
| Contracts | Calendar, Currency, Jurisdiction |
| Economic Events | Classification, Contracts, Currency, Units |
| Financial Instruments | Contracts, Currency, Classification |
| Financial Mathematics | Root Common, Calendar |
| Market Data | Currency, Units, Financial Instruments, Calendar |
| Valuation | Financial Mathematics, Statistics, Market Data, Financial Instruments |
| Actuarial | Statistics, Financial Mathematics, Calendar |

## Proposed freeze disposition
Each relationship requires an actual reusable contract and ADR-003/R1 verification. Do not admit new edges or Cargo packages. Keep consumer independence; named external owners are boundary evidence, not registrations. Preserve existing interfaces until approved migration. Distinguish generic statistical forecasting methods from business forecasting workflows. Distinguish generic contract terms from instrument-specific payoff semantics. Physical algorithm ownership remains pending inspection of existing Calculations and approval. No modifications to Accounting, Ledger Core or Rust source. Preserve FC-001–487 and all existing routes. All seven implementation gates remain open. No Rust tests executed. Next offset 54001.
