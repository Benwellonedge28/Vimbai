# Common Master reconciliation — Revision 24

Source: rust/crates/common/COMMON-DESIGN.md; pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7; blob 20b75c7e5d886b8e054936f8b787249acbd42aaf; retrieved 77,963 characters. Evidence: sections 3, 6–7, 13, 15–31, 43–52 and explicit ownership statements.

The master assigns business-specific calculation orchestration to Calculations and Application, while Financial Mathematics owns reusable methods. The owner's pure-calculation constraint narrows the former to deterministic mathematical composition; workflow belongs outside Calculations. Common remains frozen.

## Package dispositions

- advisory: Delegate advice and workflow; assess only unique numerical composition.
- assurance: Delegate audit judgement and shared statistics.
- budgeting: Delegate budget policy; assess pure numerical composition.
- capital_valuation: Delegate reusable valuation and financial mathematics.
- cost_accounting: Compare equivalent-unit and cost compositions against Costing; no independent Money or allocation.
- equity_payroll: Delegate payroll and equity policy; explicit numerical inputs only.
- group_accounting: Delegate consolidation recognition and policy.
- ifrs: Separate standard-specific policy from reusable mathematics; preserve equivalence.
- market_risk: Delegate risk models and statistical methods.
- performance_measures: Delegate reusable returns and statistics; assess unique compositions.
- ratios_statements: Separate statement construction from numerical ratios.
- reporting: Delegate reporting and formatting.
- tax: Delegate statutory rules and tax calculations to Taxation.
- tax_reporting: Delegate tax reporting and filing.
- treasury_fx: Delegate FX observations, Money and financial mathematics.
- variance: Assess pure variance composition against Costing, Budgeting and Statistics.

## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

## Next gates

Inventory every proposed file, identify its canonical owner and exact contract, compare all 300 findings individually, record unresolved dependencies and prove functional equivalence before any retirement. No unique residual capability is yet proven. No repository source modifications.
