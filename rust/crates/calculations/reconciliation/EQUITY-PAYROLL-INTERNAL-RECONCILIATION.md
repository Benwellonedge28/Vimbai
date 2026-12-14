# Revision 80 — Equity Payroll internal reconciliation
Baseline: inherited pinned repository design evidence; compare Equity, Ownership, Partnerships, Payroll, Pensions, Accounting and Common Actuarial, Calendar, Financial Mathematics, Valuation design boundaries. No source inspection or migration in this revision.

## Existing and proposed paths
All paths relative to equity_payroll/. Conditional dispositions, not deletion or implementation authority.

| Path | Disposition |
|---|---|
| `Cargo.toml` | Preserve until consumer migration |
| `src/lib.rs` | Compatibility interface |
| `src/eps.rs` | Accounting methodology; unique pure EPS composition candidate |
| `src/partnership.rs` | Partnerships; canonical allocation |
| `src/partnership_changes.rs` | Partnerships and Ownership |
| `src/partnership_closure.rs` | Partnerships and Accounting |
| `src/payroll.rs` | Payroll |
| `src/payroll_accounting.rs` | Accounting and Payroll |
| `src/pension.rs` | Common Actuarial, Pensions and Accounting; compare group_accounting pension |
| `src/share_capital.rs` | Equity and Ownership |
| `src/share_registry.rs` | Ownership |
| `src/remuneration/mod.rs` | Payroll |
| `src/remuneration/gross_to_net.rs` | Payroll and Taxation |
| `src/remuneration/net_to_gross.rs` | Payroll; canonical solver, explicit discontinuities and nonunique roots |
| `src/remuneration/overtime.rs` | Payroll; supplied eligibility and rate |
| `src/remuneration/prorating.rs` | Payroll and Calendar |
| `src/remuneration/benefits_valuation.rs` | Valuation and Actuarial |
| `src/equity/mod.rs` | Equity |
| `src/equity/dilution.rs` | Equity and Financial Mathematics |
| `src/equity/rights_issue.rs` | Equity and Valuation |
| `src/equity/bonus_issue.rs` | Equity and Ownership |
| `src/equity/dividend_allocation.rs` | Equity and Financial Mathematics |
| `src/retirement/mod.rs` | Pensions |
| `src/retirement/contributions.rs` | Pensions and Payroll |
| `src/retirement/projected_benefits.rs` | Actuarial |
| `src/retirement/funding_ratio.rs` | Pensions; canonical ratio arithmetic |
| `tests/payroll_vectors.rs` | Preserve regression tests |
| `tests/equity_vectors.rs` | Preserve regression tests |
| `tests/pension_consistency.rs` | Preserve cross-package equivalence tests |

## Numerical acceptance vectors (not executed Rust tests)
- Gross 1000, supplied deductions 150 and 50: net 800; no implied tax eligibility. Gross-up with supplied flat 20% deduction: net 800 implies gross 1000; discontinuous schedules require explicit root status.
- 10 eligible overtime hours at 12/hour times supplied 1.5 multiplier: 180. Proration 3000 times 10/30: 1000, only with supplied basis.
- 100 existing equal-rights shares plus 25 new shares: old fraction 80%; not a control determination. Two-for-one split preserves ownership fractions.
- Dividend 100 allocated equally among three: exact total 100; deterministic residual using supplied rounding and tie-break policy. Partnership entitlement weights must be supplied, not inferred from capital.
- Basic EPS 120000 attributable earnings / 60000 weighted-average shares = 2; zero denominator undefined. Accounting supplies numerator, denominator and instrument treatment; no diluted EPS eligibility decision in kernel.
- Pension obligation roll-forward 1000000+80000+50000+20000-60000=1090000. Plan assets 800000 / obligation 1000000 = 80% funding ratio, not solvency determination. Compare both pension implementations before consolidation; actuarial models delegate.

## Migration and admission
No permanent package approved. Preserve every public interface and historical result provenance until canonical APIs, consumer graph, exact Money and rounding parity, error parity, and regression vectors verified. Missing API blocks migration, never authorises Common edits or fallback. No payroll runs, registry, journals, benefit eligibility, tax determination or accounting recognition in Calculations. Domain-exclusive mathematics stays with domain; generic allocation, discounting, ratios and solvers delegate. EPS composition requires cross-domain reuse and absence of canonical equivalent. OVL-018,059,060,069,116,148,149,151,210 remain open. No source changes.
