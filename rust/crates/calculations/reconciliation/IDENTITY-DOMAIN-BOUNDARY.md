# Identity domain boundary — revision 50

Baseline: ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full continuation retrieval of domains/identity/DOMAINS-IDENTITY-DESIGN.md (90,284 characters) and IDENTITY-DESIGN.md (70,623 characters); comparison based on extracted ownership passages.

## Evidence
- DOMAINS-IDENTITY-DESIGN: “Shareholding and equity calculations | Equity”; prohibits calculating ownership percentages, maintaining share capital, executing share transfers or establishing an independent ownership ledger.
- IDENTITY-DESIGN: beneficial owner identity verification belongs here, while ownership percentages, shareholdings and control relationships remain with ownership and equity components.

## Disposition and acceptance matrix
| Capability | Disposition | Acceptance gate |
|---|---|---|
| Identity verification | Exclude | No credentials, identity lookup or verification dependency in pure functions |
| Ownership proportions | Delegate generic rational/decimal arithmetic to Common; Equity owns shareholding semantics | Exact fractions; zero denominator explicit; no assumed equal rights |
| Indirect economic interests | Conditional specialised numerical composition only | Explicit supplied weights; distinguish paths from control; no inferred legal owner; cycles rejected or explicitly modelled by authoritative caller |
| Voting and economic rights | Equity/Ownership supply distinct inputs | Unequal voting rights never inferred from capital proportion |
| Threshold comparison | Generic numerical comparison only | Equality boundary explicit; no default statutory threshold or legal conclusion |
| Share capital and transfers | Exclude administration; preserve existing unique pure equity formulas | No mutation, posting or transfer authorisation |
| Identity-linked financial data | Caller supplies minimal numeric inputs | Same numeric inputs produce same result regardless of identity; no personal data required |

## Migration gates
No new identity calculation package. Preserve existing equity_payroll and group_accounting interfaces until canonical API availability and equivalence tests are established. No deletion or ownership transfer authorised. OVL-058, OVL-116 and OVL-210 remain open. Common, Domains and Ledger Core unchanged. No Rust implementation inspected in this revision.
