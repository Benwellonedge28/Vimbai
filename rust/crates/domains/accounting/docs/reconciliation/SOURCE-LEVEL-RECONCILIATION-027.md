# Source-level reconciliation 027
Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575. First 5,000 characters of each source, not full audit.

| Source | Blob | Total characters |
|---|---|---:|
| doubtful_debts.rs | 61092bbbf86621edebf48b774bf6c572edd73ea6 | 16414 |
| tax.rs | 62479f069a132fc60c5c02c1f303a3ba22b73c78 | 11350 |
| payroll.rs | 077e60047c87a447f5d664bfcf186f88b59ad704 | 26235 |
| company_accounting.rs | f56f0f93defb59bef11e718227414676a5c76279 | 42303 |

## Impairment
Preserve movement-only allowance postings, reversal history and distinction from write-off. `standing` queries account balance with None date; require explicit consistent effective snapshot and allowance scope. `provide` calls positive for target; verify whether zero release is rejected before migration. Replace daily identity with decision identity, exposure scope and revision. Consume approved Receivables evidence; Accounting selects impairment treatment; no duplicate risk model. Concurrent adjustments require expected prior allowance and durable receipt.

## Tax
`holds_tax` matches names containing vat or tax and excludes expense. Replace with versioned purpose and tax obligation references; names remain legacy migration evidence. `tax_due` reads 4000 entries with children, filters posted and dates, classifies all debits as reclaimable and credits as collected. Distinguish settlement, refunds, opening balances, transfers and actual tax recognition. Validate dates through Common contract. Use complete ledger services snapshot; reconcile opening plus movements to closing; never infer statutory liability from net activity alone. Taxation determines obligations and rates, Accounting owns treatment.

## Payroll
Preserve stated payroll amounts and gross/net/contribution reconciliation; no rate calculation. Existing named account resolution checks existence but not kind in shown branch; require typed purpose and authorisation. Automatic first match must become explicit ambiguity handling. Support multiple liability recipients, currencies, effective intervals and approved run revisions. Grouped legacy deduction notes remain readable. Posting intent must reference approved payroll evidence, not pay funds.

## Equity
Opening documentation states flat 10% dividend withholding irrespective of declared withholding; replace with authoritative Taxation determination. Shared shareholder rows must remain single authority under Ownership/Equity, not a second register. `kept` lists 1000 before filtering; use complete scoped snapshot. Share counts default to zero on invalid i64 input; validate authoritative quantity and precision contracts. Preserve capital, dividends, reserves and retained earnings reports; distinguish returned journal intent from committed receipt. Historical records immutable; corrections explicit and approved.

## Verification limits
No Common or Calculations Rust source read. No repository changes. Remaining function bodies, callers, adapter transaction semantics and upstream API signatures unverified. Proposed interfaces are logical, not claimed existing Rust APIs.
