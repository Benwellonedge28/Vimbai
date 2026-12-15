# Design Dependency Gaps

Baseline: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Design-only upstream review; no Common or Calculations Rust files read. No upstream changes authorized.

| Candidate | Planned authority | Gate |
|---|---|---|
| Exact money and rounding | Common | specialist contract review |
| FX conversion | Common currency/financial math | rate provenance and precision contract |
| Interim accrual allocation | Common first; residual Calculations only if admitted | conservation and deterministic as-of test |
| Consolidation arithmetic | Common first; residual Calculations only if admitted | reciprocal matching and currency tests |
| Lease/provision measurement | Common valuation/financial math | versioned assumptions and model evidence |
| Payroll accounting | Accounting consumes approved payroll facts | no payroll computation duplication |
All gates open; no API availability or implementation certification claimed. No local substitute for missing canonical capabilities.


## Batch 010
All 17 Common designs now have preliminary coverage. See reconciliation/REMAINING-COMMON-SPECIALIST-AUTHORITY.md and MEASUREMENT-EVIDENCE-BOUNDARY.md for ten additional design boundaries. Full design and API verification remain pending; no Common or Calculations Rust source was used.


## Batch 011
See accounting/docs/reconciliation/CALCULATIONS-ACCOUNTING-MIGRATION-BOUNDARY.md (relative to domains). Revision 8 controls; no residual Calculations model certified. Design-only evidence; canonical API availability and migration parity remain open.
