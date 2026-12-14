# Market Data design comparison — Revision 21

Baseline: `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Source: `rust/crates/common/market_data/MARKET-DATA-DESIGN.md`, 125483 characters retrieved via pinned MRM context. Capability review based on section headings and explicit ownership statements, not exhaustive path equivalence.

## Evidence and decisions

Sections 4, 9–24, 29–42, 43–50 and 61 establish observation ownership, exact representation, historical resolution, provenance, integration and migration of existing FX tables.

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

## Package dispositions

- `treasury_fx/`: Delegate FX observations, source resolution and freshness to Market Data; delegate conversion arithmetic to canonical financial mathematics. Never use a fixed FX table or unknown-rate unity fallback.
- `market_risk/`: Risk owns VaR, expected shortfall, stress and exposure assessment; Statistics owns generic methods; consume pinned market observations.
- `capital_valuation/`: Delegate pricing and model calibration to Valuation; consume versioned observations and distinguish observed from model-derived curves.
- `budgeting/`: Consume validated economic assumptions and observation vintages; do not select providers.
- `performance_measures/`: Delegate statistical and financial mathematics; preserve observation provenance.
- `ifrs/`: Consume authoritative valuation measurements; Accounting owns recognition.
- `group_accounting/`: Consume approved historical FX observations; Accounting owns translation policy.
- `variance/`: Compare validated observations; no independent price resolution.
- `advisory/`: No independent market-data providers or investment decision engine.
- `reporting/`: Preserve observation provenance and distinguish observed and estimated values.

## Verification gates

- Test missing FX, stale observations, corrected vintages, conflicting providers and historical replay; require authoritative resolution and explicit errors.
- Verify observed versus calibrated curves and canonical Money conversion.
- OVL-065, OVL-066, OVL-116 and OVL-210 remain open; map each affected path to an authoritative API and prove parity before retirement.
- No Common or Ledger Core modifications; no implementation or deletion authorised.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.
