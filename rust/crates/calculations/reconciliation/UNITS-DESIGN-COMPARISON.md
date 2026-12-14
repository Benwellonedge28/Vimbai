# Units design comparison — Revision 23

Source: `rust/crates/common/units/UNITS-DESIGN.md`, pinned Common commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Retrieved 98,095 characters. Evidence: sections 3.1–3.3, 10–13, 25–26, 32, 37.3 and 45. Capability-level comparison based on headings and explicit ownership excerpts, not exhaustive file equivalence.

Section 3.1 assigns unit identities, definitions, quantities, dimensions, conversion, uncertainty representation and packaging to Units; production costing to Costing; equivalent-unit calculations to Cost Accounting; monetary arithmetic to Money. Section 3.3 excludes cost allocation and equivalent-unit costing from Units. This exclusion is not proof that Calculations is the final owner. Compare Costing and Financial Mathematics before authorising migration or retention.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

## Package dispositions

- cost_accounting: Separate completion-weighted quantities, FIFO and weighted-average equivalent-unit formulas from production costing policy; preserve all cases until owner and equivalence are verified.
- variance: Reject incompatible dimensions; convert only through canonical Units.
- budgeting: Consume canonical physical quantities and explicit assumptions.
- performance_measures: Preserve compound dimensions and denominator semantics.
- capital_valuation: Consume validated quantities; delegate valuation.
- equity_payroll: Use canonical labour and time quantities; Calendar owns temporal calculations.
- market_risk: Preserve exposure dimensions; delegate risk policy.
- ifrs: Separate physical measurements from accounting recognition.
- reporting: Delegate presentation and formatting.
- advisory: Consume validated quantities without defining conversions.
- assurance: Check evidence of dimensional validity without implementing conversion.
- group_accounting: Aggregate only compatible quantities under approved scope.
- ratios_statements: Distinguish dimensionless ratios from compound units.
- tax: Consume validated statutory measurement inputs; Taxation owns rules.
- tax_reporting: Preserve measurement evidence and approved tax outputs.
- treasury_fx: Distinguish physical units from currency and FX semantics.

## Verification gates

Test incompatible dimensions, exact and affine conversion, contextual conversion missing evidence, compound units, uncertainty preservation, precision, and equivalent-unit FIFO/weighted-average parity. OVL-063, OVL-064, OVL-079, OVL-116 and OVL-210 remain open. No Common or Ledger Core modifications; no deletion or implementation authorised.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.
