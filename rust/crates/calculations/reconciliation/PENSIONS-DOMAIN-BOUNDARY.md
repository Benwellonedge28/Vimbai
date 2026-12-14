# Pensions domain boundary — Revision 64

Source: rust/crates/domains/pensions/PENSIONS-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 91,067 characters; selected ownership passages reviewed. Design explicitly identifies duplicated obligation and plan asset roll-forwards in equity_payroll/src/pension.rs and group_accounting/src/pension.rs, both using f64 monetary amounts. Specialist reconciliation of net interest, remeasurements and asset ceilings required.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Obligation roll-forward | One pure composition candidate; preserve both legacy APIs pending equivalence | 1000000+80000+50000+20000-60000=1090000; signed adjustments explicit |
| Plan assets | Same canonicalisation gate; no portfolio administration | 900000+40000+30000-60000=910000; distinguish actual return from interest component |
| Funding ratio | Delegate generic ratio; scheme policy external | 910000/1090000; zero obligation undefined, not 100% |
| Net interest | Delegate rate/time mathematics; accounting supplies basis and timing | 100000 at 5% for one year =5000 only under supplied simple convention; intra-period flows explicit |
| Remeasurement and ceiling | Accounting selects components and applicable ceiling; pure arithmetic only | 120 assets less 100 obligation gives 20 surplus before supplied ceiling; ceiling 12 yields 12 under explicit applicable policy |
| Defined contribution | Generic exact contribution arithmetic; Pensions supplies entitlement | 1000 eligible base times 5%=50; no default rate |
| Actuarial measurement | Delegate mortality, survival, projected unit credit, commutation and life contingent models to Common Actuarial | Missing assumptions fail; no invented mortality or certified valuation claim |
| Retirement projections | Delegate Financial Math, Statistics, Calendar and Valuation | Explicit contribution timing, inflation, fees and uncertainty; no guarantee |

Use exact Money for authoritative amounts; approximate probabilities carry precision/error contracts and explicit conversion. Preserve historical assumptions, model versions, dates, rounding and signed component semantics. No scheme records, accounting policy selection, postings, data access or actuarial certification inside Calculations. Before consolidation inventory both APIs and consumers, compare component semantics and historical fixtures, test zero/negative balances, irregular dates, asset ceilings, settlements and remeasurements, verify canonical APIs and migration compatibility. No deletion until equivalence and specialist review. OVL-018, OVL-048, OVL-116, OVL-151, OVL-210 remain open. No new pensions calculations package justified.
