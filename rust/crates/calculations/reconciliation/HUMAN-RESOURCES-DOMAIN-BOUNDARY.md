# Human Resources boundary — Revision 49

Source: `rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Complete continuation retrieval (145062 characters); selected ownership passages reviewed, not implementation equivalence.

Evidence: HR-032 preserves time-zone context; HR-044 exact leave quantities; HR-053 Payroll remuneration authority; HR-055 distinguishes benefit eligibility from monetary calculation; HR-058 Insurance calculations remain within Insurance; HR-059 prohibits tax duplication. Design identifies two-place rounding and invalid parsing returning zero. Leave migration from Payroll is conditional on approval.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Leave accrual | HR owns policy and entitlement; delegate generic arithmetic | Fractional hours preserved; expiry/carry-forward supplied externally; no entitlement decision |
| Working time | Calendar duration; HR schedule semantics | Explicit time zone and daylight-saving ambiguity; no implicit 24-hour day |
| Remuneration and benefits | Payroll owns monetary calculation | No duplicate payroll engine; supplied rates and quantities only |
| Labour variance | Existing specialised variance/cost accounting candidate; OVL-063 open | Actual cost minus standard cost reconciles to rate and efficiency components on identical bases; sign convention explicit |
| Workforce metrics | Statistics generic aggregation; Analytics/HR metric semantics | Missing headcount distinct from zero; denominator and weighting explicit |
| Pensions and insurance | Pensions/Insurance domain; Common Actuarial models | No duplicate mortality or benefit eligibility logic |
| Tax and deductions | Taxation and Payroll authority | No statutory rate defaults or legal determination |
| Numeric boundary | Common Money and exact quantities | Invalid decimal returns typed error; no implicit two-place rounding; explicit residuals |

Labour variance example under cost-positive convention: actual hours 12, standard hours 10, actual rate 6, standard rate 5; rate variance 12*(6-5)=12, efficiency variance (12-10)*5=10, total 22=72-50. Currency and hour units must match; no automatic favourable/unfavourable label. Zero standard hours permits absolute difference but percentage may be undefined. Historical results preserved; no deletion until canonical API and parity tests pass. No Common, HR, Payroll or ledger changes authorised.
