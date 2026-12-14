# Standards design comparison — Revision 22

Source: `rust/crates/common/standards/STANDARDS-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Retrieved 114009 characters. Evidence reviewed: headings, explicit ownership statements and section 4.1 ownership table. This is capability-level reconciliation, not exhaustive file-level equivalence.

Sections 18–27 cover applicability, adoption, conflicts and conformance; 28–31 accounting and Ledger Core; 33 taxation; 35 reporting and XBRL; 37 continuous reporting; 41 provenance; 54 migration; 56–60 verification.

Conflict: section 4.1 assigns IFRS algorithms to existing IFRS calculation components. Reconcile this historical reference against Financial Mathematics and Valuation ownership without editing Common. Preserve all existing functions until canonical implementation and parity are demonstrated.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

## Package dispositions

- `ifrs/`: Separate recognition and measurement policy from numerical kernels; map each IFRS algorithm to its canonical owner and test historical results.
- `group_accounting/`: Delegate consolidation, goodwill and elimination policy to Accounting; preserve numerical equivalence.
- `reporting/`: Delegate statement construction, taxonomy and XBRL validation to Reporting.
- `tax/`: Delegate statutory applicability and tax rules to Taxation.
- `tax_reporting/`: Consume approved tax results and reporting requirements.
- `assurance/`: Delegate professional judgments and evidence assessments to Audit/Assurance.
- `capital_valuation/`: Delegate measurement models to Valuation and reusable arithmetic to Financial Mathematics.
- `equity_payroll/`: Consume approved statutory and accounting parameters from owning domains.
- `ratios_statements/`: Separate ratio mathematics from disclosure and statement semantics.
- `advisory/`: Consume approved standards context; do not infer compliance.
- `budgeting/`: Consume approved budget policy; do not implement standards applicability.
- `cost_accounting/`: Delegate inventory costing policy to Costing/Accounting.
- `market_risk/`: Delegate regulatory risk policy to Risk/Compliance.
- `performance_measures/`: Separate mathematical metrics from mandated disclosures.
- `treasury_fx/`: Consume approved translation policy and rate observations.
- `variance/`: Consume approved measurement basis and delegate generic arithmetic.

## Open findings and gates

OVL-058, OVL-070, OVL-071, OVL-072, OVL-074, OVL-116, OVL-148 through OVL-154 and OVL-210 remain open. Require per-function owner mapping, versioned inputs, canonical API availability, historical parity, explicit missing-input errors, and no duplicate registry or policy execution. No deletion or source modification authorised.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.
