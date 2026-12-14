# Source reconciliation 114 — Advisory continuation

Pinned commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`; context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Four files read from offset 10437; all return next offset 14437. Three other files already reached EOF.

| File | Blob SHA | Evidence and proposed gate |
|---|---|---|
| audit.rs | 8364e0472195716af85d98aa84aa1b0e763818f7 | Overall clean only checks material/significant counts, not evidence completeness; empty population can be effective; missing type defaults preventive. Audit owns assessment. Unknown deficiency or missing evidence cannot imply effectiveness. Preserve signed transfer-pricing adjustment and separately labelled absolute total; validate range and currency. |
| lib.rs | 6192ece76391ebc782a0b61367f5e98a0a8517bd | Director fixture expects 200000/157000 = 1.27, not independently defined CEO pay ratio. Construction fixture expects missing estimate to imply 100% progress and negative profit floored at zero. Keep historical fixtures separately; corrected arithmetic must preserve signed difference and missing estimate error. Accounting owns recognition. |
| portfolios.rs | e6e592f532f631a68beda82e4fb7b395f3fa4a36 | Fixture expects fund return .08, benchmark .06, alpha -1 percentage point, tracking error 2 points, information ratio -.5. Correct simple active return +2 points and information ratio +1 if tracking error independently valid. Preserve concentration, allocation and gap capabilities; no fixed model assumptions. |
| studies.rs | 5821f72150445daa70784d4ab2c2343f8e651837 | Subsequent-event output lists litigation only, disclosure flag any event; Accounting owns classification and disclosure. Household uses Money::sum, minus, BTreeMap category accumulation, assets/liabilities sums; preserve exact arithmetic and deterministic ordering. money_of silently defaults invalid amounts to zero; zero income yields zero savings rate; fixed health bands; two-place category and monetary output. Use typed input errors, explicit undefined ratio, explicit precision and external assessment policy. |

## Acceptance gates (proposed, not executed)
- Empty control population: insufficient evidence, not effective. Unknown deficiency: typed validation or indeterminate evidence.
- Fund .08 minus .06 = .02; .02/.02 = 1, with aligned periods and supplied tracking error. No claim of risk-adjusted alpha without a specified model.
- Construction value 500, incurred 600, estimated 650: progress 600/650, indicative revenue 500*600/650, signed difference approximately -138.46 at two-place presentation; recognition is external. Missing estimate is not completion.
- Household income 100, expense 120: surplus -20, savings rate -20%; income zero: undefined ratio. Exact category totals reconcile to full population; mixed currencies require explicit conversion or separate totals.
- Preserve public interfaces and historical fixtures until consumer migration and independently tested replacement. No Common, Domain or Ledger Core edits. No Rust tests executed; no finding closed.

Next: read audit.rs, lib.rs, portfolios.rs, studies.rs at offset 14437. Retrieved character counts: audit 14436/17457; lib 14436/16727; portfolios 14436/15539; studies 14436/26520; contracts 2728/2728; substantive_testing 5524/5524; treasury 10137/10137.
