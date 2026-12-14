# Revision 88 — Tax Reporting internal reconciliation

Design evidence: package inventory in Revision 87; previously reconciled Taxation Rev29, Accounting Rev27, Reporting Rev35, Common Financial Mathematics, Calendar, Standards and Tax internal Rev87. This is a design comparison, not a fresh source audit. Tax Reporting is a conditional migration candidate, not a permanent independent tax engine. No Common or domain changes authorised.

| Exact inventory path | Proposed disposition |
|---|---|
| `tax_reporting/Cargo.toml` | Preserve manifest and dependency compatibility |
| `tax_reporting/src/lib.rs` | Temporary forwarding facade |
| `tax_reporting/src/credit.rs` | Taxation; compare tax credits and R&D credit |
| `tax_reporting/src/grants.rs` | Accounting grant recognition; Taxation tax effects |
| `tax_reporting/src/group.rs` | Taxation group determination; compare tax/src/group.rs |
| `tax_reporting/src/provision.rs` | Accounting recognition; Taxation statutory amounts |
| `tax_reporting/src/risk.rs` | Risk and Taxation; compare tax/src/risk.rs |
| `tax_reporting/src/vat.rs` | Taxation; compare tax indirect VAT candidate |
| `tax_reporting/src/xbrl.rs` | Reporting serialization and taxonomy mapping |
| `tax_reporting/src/tests.rs` | Preserve regression coverage |
| `tax_reporting/src/reconciliation/mod.rs` | Conditional numerical facade |
| `tax_reporting/src/reconciliation/effective_tax_rate.rs` | Financial Mathematics ratio; Accounting numerator and denominator selection |
| `tax_reporting/src/reconciliation/current_tax.rs` | Taxation determination; Accounting recognition |
| `tax_reporting/src/reconciliation/tax_to_accounting.rs` | Accounting reconciliation and supplied difference arithmetic |
| `tax_reporting/src/deferred_tax/mod.rs` | Conditional numerical facade |
| `tax_reporting/src/deferred_tax/temporary_differences.rs` | Accounting classification; checked subtraction only |
| `tax_reporting/src/deferred_tax/reversal_schedule.rs` | Accounting reversal assumptions; Calendar dates |
| `tax_reporting/src/deferred_tax/rate_change_effect.rs` | Accounting recognition; supplied rate difference arithmetic |
| `tax_reporting/tests/provision_vectors.rs` | Preserve provision vectors |
| `tax_reporting/tests/deferred_tax_vectors.rs` | Preserve deferred tax vectors |

## Numerical contracts and acceptance vectors
- Supplied asset carrying amount 120 and tax base 100: difference 20; supplied applicable rate 25% yields illustrative liability magnitude 5, only under caller-selected taxable classification. Liability-side differences must use explicitly supplied orientation; never infer classification from sign alone.
- Deductible difference 40 at 25% yields potential asset magnitude 10; recognition eligibility and recoverability remain Accounting decisions. No automatic recognition or netting.
- Rate change 20% to 25% on unchanged taxable difference 100 yields increase 5; distinguish rate effects from base changes, recognition channel supplied externally.
- Current tax 30 and deferred expense 5 on supplied pretax profit 200 yields effective rate 17.5%; zero profit undefined; negative profit retains signed result without compliance inference.
- Expected tax 40 plus supplied reconciliation adjustments -5 and +3 equals 38; declared 37 yields discrepancy +1. Never force balance or invent adjustments.
- Opening deferred liability 20 plus origination 8 minus reversal 3 plus rate effect 2 equals 27; preserve movement categories and sign convention.
- VAT output 15 less eligible input 9 equals 6, eligibility supplied by Taxation. No implicit rate or eligibility.
- Reversal schedule 60 and 40 must conserve supplied 100 difference; date-specific rates 20% and 25% yield 22 undiscounted under supplied measurement method. Calendar owns dates; no discounting assumption or legal conclusion.
- Reject missing rates, mismatched currencies, duplicate movement identifiers, inconsistent periods and ambiguous sign conventions. Preserve exact Money, explicit rounding and rate precision, effective and knowledge dates, framework/version and provenance. No fixed tax rates or hardcoded tolerances. Distinguish missing from zero.

## Migration and dependency gates
Compare tax/src/group.rs, tax/src/risk.rs, tax/src/rd_credit.rs, reporting/src/xbrl.rs, IFRS provisions and existing Accounting/Taxation interfaces. Preserve public signatures, error behavior, feature flags, historical vectors and consumer coverage until equivalence is demonstrated. Canonical API absence blocks migration; no local fallback. No statutory determination, recognition, posting, netting eligibility, filing, serialization, persistence or workflow in Calculations. Tests above are specifications, not executed Rust tests. OVL-061, OVL-062, OVL-069, OVL-074, OVL-078, OVL-116, OVL-154, OVL-210 remain open. No finding closure or source deletion authorised.
