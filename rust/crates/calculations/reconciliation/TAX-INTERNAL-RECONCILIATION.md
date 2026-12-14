# Revision 87 — Tax internal reconciliation

Baseline: Revision 86 package inventory; prior Taxation Rev29 and Common design comparisons at pinned repository baseline. No new source audit. Conditional retention only for unique reusable tax compositions; no statutory authority. Taxation selects tax base, eligibility, rates, bands, credits, treaties, effective dates and rounding policy; Regulatory supplies rule references; Accounting owns recognition and posting intent. Common owns exact Money, allocation, generic arithmetic, currency, calendar and valuation. No Common changes authorised.

| Inventory path | Proposed owner / disposition |
|---|---|
| `tax/Cargo.toml` | Compatibility manifest |
| `tax/src/lib.rs` | Compatibility interface |
| `tax/src/capital_gains.rs` | Taxation; Valuation and Financial Mathematics |
| `tax/src/corporate.rs` | Taxation |
| `tax/src/filings.rs` | Taxation / Reporting |
| `tax/src/group.rs` | Taxation; reconcile tax_reporting |
| `tax/src/rd_credit.rs` | Taxation; supplied credit composition candidate |
| `tax/src/returns.rs` | Taxation / Reporting |
| `tax/src/risk.rs` | Taxation / Risk |
| `tax/src/service.rs` | Taxation service |
| `tax/src/statutory.rs` | Taxation / Regulatory |
| `tax/src/transfer_pricing.rs` | Taxation / Valuation |
| `tax/src/direct/mod.rs` | Conditional numerical interface |
| `tax/src/direct/personal_income.rs` | Taxation |
| `tax/src/direct/progressive_bands.rs` | Specialist progressive band candidate |
| `tax/src/direct/corporate_income.rs` | Taxation |
| `tax/src/direct/withholding.rs` | Taxation; delegate multiplication |
| `tax/src/indirect/mod.rs` | Conditional numerical interface |
| `tax/src/indirect/value_added.rs` | Taxation; inclusive/exclusive composition candidate |
| `tax/src/indirect/sales_tax.rs` | Taxation |
| `tax/src/indirect/excise.rs` | Taxation / Units |
| `tax/src/indirect/customs.rs` | Taxation / Trade |
| `tax/src/adjustments/mod.rs` | Conditional numerical interface |
| `tax/src/adjustments/allowances.rs` | Taxation |
| `tax/src/adjustments/loss_carryforward.rs` | Taxation |
| `tax/src/adjustments/credits.rs` | Taxation |
| `tax/src/adjustments/apportionment.rs` | Common exact allocation |
| `tax/src/international/mod.rs` | Taxation |
| `tax/src/international/foreign_tax_credit.rs` | Taxation |
| `tax/src/international/treaty_calculations.rs` | Taxation / Regulatory |
| `tax/src/international/minimum_tax.rs` | Taxation |
| `tax/tests/effective_dated_rules.rs` | Preserve historical parameter tests |
| `tax/tests/unknown_jurisdiction.rs` | Preserve missing context tests |
| `tax/tests/progressive_bands.rs` | Preserve band regression tests |
| `tax/tests/tax_reconciliation.rs` | Preserve conservation tests |

## Numerical contracts and acceptance vectors

- Progressive bands: supplied marginal schedule [0,100] at 0%, (100,200] at 10%, above 200 at 20%; base 250 gives 20. Reject overlapping bands, gaps without explicit treatment, reversed bounds and missing rates. Negative bases require explicit supplied treatment. No implicit jurisdiction defaults.
- Exclusive tax: 100 at 15% gives 15 tax and 115 gross. Inclusive 115 at 15% gives 100 base and 15 tax. Reject zero divisor; explicit rounding stage and residual allocation. Compound versus additive taxes require supplied order: 100 at 10% then 5% on 110 gives 115.5, additive gives 115.
- Capital gain: supplied proceeds 150, basis 100, allowable costs 10 gives 40; no independent eligibility decision. Withholding 200 at 5% gives 10. Supplied credit 20 against liability 50 gives 30; refundability and floors supplied, not inferred.
- Allocation 100 at weights 3:2 gives 60 and 40; use canonical exact allocation. Unknown rate or rule version yields typed missing input, never zero. Same immutable input and rule snapshot gives identical output. Historical recalculation preserves original evidence; no mutation.
- Effective dates, jurisdiction and rule versions are caller-selected provenance, not legal conclusions. Six-decimal wire boundary is not internal precision or statutory rounding. No filing, workflow, database, network, clock, authentication or ledger posting.

## Migration and overlap gates

Reconcile tax/group and tax_reporting group tax (OVL-061); tax/risk and Risk (OVL-062); R&D credit (OVL-078); current/deferred tax (OVL-154). Tax reporting owns no competing tax calculation; Accounting selects recognition and measurement. Compare equations, error contracts, rounding, dependencies and consumers before removing any legacy interface. Missing canonical APIs block migration; no fallback. OVL-058,069,116,210 also remain open. No finding closed. Acceptance vectors are design specifications, not executed Rust tests.
