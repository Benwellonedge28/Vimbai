# NPO domain boundary — revision 59

Source: rust/crates/domains/npo/NPO-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Complete retrieval 84,350 characters after retry; selected ownership passages reviewed, not implementation audit. Existing NPO services were combined to prevent duplicate fund arithmetic. Design identifies unsupported opening balances, incomplete statements of activities and non-persisted impact results. NPO owns protected principal and spending restrictions; Investment owns portfolio management. Budgeting and Costing own their respective operational policies.

| Capability | Disposition and acceptance |
|---|---|
| Fund arithmetic | Generic exact summation delegates to Common; no parallel balance store or ledger replay. Opening balances and recognised adjustments supplied by authoritative accounting; missing is not zero. |
| Grant allocation | Generic allocation delegates to Common Financial Mathematics; 100 at weights 3:2 yields 60 and 40; deterministic residual; NPO supplies eligibility and restrictions. |
| Programme expense allocation | Preserve unique Cost Accounting compositions; Costing supplies drivers and eligible expenses; allocation conserves source amount and currency. |
| Endowment | Delegate return, discounting and valuation to Common; Investment supplies portfolio results; no spending authorisation or protected-principal policy in Calculations. |
| SROI | Candidate specialised numerical composition only; supplied outcome values, attribution, deadweight, displacement, drop-off and discount methodology; no invented defaults. For illustrative independent adjustments, 200 outcome value times 0.8 times 0.75 / 100 investment = 1.2; zero denominator explicit failure; do not assume adjustment independence in production. |
| Programme ratios | Delegate generic ratios; supplied eligible numerator and denominator, consistent period and currency; zero denominator undefined; no universal efficiency thresholds. |
| Budget variance | Preserve existing variance authority; Budgeting defines baseline and favourable direction; missing actual is not zero. |
| Consolidation and statements | Accounting owns scope, elimination, recognition; Reporting presentation; pure arithmetic only, no fund totals substituted for recognised net assets. |

Exact Money, explicit method versions, effective dates, rounding and historical inputs required. SROI estimates remain estimates; no financial posting or outcome recognition. No separate NPO calculation package justified. OVL-059,073,116,210 remain open; canonical APIs, consumer mapping and equivalence tests required before migration. No deletion or domain changes authorised.
