# Calculations design migration boundary — batch 011

Baseline: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Design documents only; no upstream Rust source inspected. Each source below was read through character 3000; remaining text is pending.

| Design path under calculations/ | Git blob |
|---|---|
| CALCULATIONS-DESIGN.md | 16201457a7451265e639d7630e4f4793aaa2e885 |
| group_accounting/GROUP-ACCOUNTING-CALCULATIONS-DESIGN.md | 262eae5164e084bd03abcf786643bb4d9f2997fe |
| ifrs/IFRS-CALCULATIONS-DESIGN.md | 0899b69b8c45e6ba40b4dd536f2f75dd7b0ece49 |
| ratios_statements/RATIOS-STATEMENTS-CALCULATIONS-DESIGN.md | ffd1d7ef182e5a805d10caa0ea38add5b32aaee0 |
| reconciliation/FORMULA-OWNERSHIP-MATRIX.md | 4b47f21ebc38a823e52f758085999e9a64653ba3 |
| reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md | b1452970a5ce6674bfabf4855af7292de6c051b5 |

Revision 8 controls: candidate trees are inventories; no residual model certified. Generic mathematics belongs to Common; domain-exclusive semantics belong to the authoritative domain. Missing canonical APIs block migration. Accounting owns recognition, accounting classification, consolidation perimeter and elimination treatment, statement semantics and posting intentions; it consumes ownership facts, valuation and actuarial results. Regulatory owns authoritative regulatory requirements; Reporting owns presentation. No source relocation or deletion is authorized by this design.

| Capability | Accounting responsibility | Delegation and acceptance |
|---|---|---|
| Acquisition/goodwill | Select basis, recognition and bargain purchase treatment | Common valuation and exact arithmetic; test consideration 800 + measured NCI 200 minus net assets 900 = 100; negative residual requires assessment |
| NCI | Select measurement policy and eligible net assets | Ownership facts; 20% of 900 = 180 only when proportional method selected |
| Elimination | Determine reciprocal relationships, currency basis and elimination scope | Exact arithmetic; reject same-direction and unmatched currency legs; preserve evidence |
| Lease | Recognition, modification and remeasurement decisions | Common discounting and EIR; missing rate is explicit failure |
| Revenue | Select obligations and allocation basis | Canonical allocation; sum of allocated amounts equals price, deterministic residual |
| Pension | Recognition and disclosure | Common Actuarial results with model and assumption versions |
| Statements | Classify and aggregate authoritative balances under policy | Ledger services snapshot; generic aggregation delegated; no second ledger |
| Ratios | Select accounting inputs and interpretation | Common financial math; undefined denominator is typed outcome |
| Interim reporting | As-of recognition and disclosure | Calendar and explicit dates; projected amounts distinguished from committed balances |

Migration gates: inventory old interfaces from design, identify consumer compatibility obligations, verify canonical target contracts, preserve historical outputs under old versions, require parity and corrected-policy vectors before retirement. No new mathematical engine or compatibility facade may silently reproduce an upstream algorithm. All dispositions are design-level candidates, not executable verification.
