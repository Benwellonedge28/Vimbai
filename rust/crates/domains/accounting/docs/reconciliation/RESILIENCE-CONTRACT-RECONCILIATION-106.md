# Resilience contract reconciliation — 106

Archive-based review; no new source inspection. Proposed allocations are not verified interfaces.

## SECURITY
Proposed allocation: execution/ports.rs; policy/resolution.rs

Bind trusted scope, actor, action, decision digest, policy revision and approval evidence. Recheck authority at submission and at protected read; cached decisions confer no permission. Redact inaccessible evidence and counts. Accounting specifies business controls; security and access-control enforce them.

## RECOVERY
Proposed allocation: execution/outcome_resolution.rs; execution/recovery.rs

Persist correlation through established execution contracts. Distinguish not submitted, unknown, committed and authoritative rejection. Timeout is unknown; query original operation before retry. If receipt and register disagree, repair metadata from verified evidence without reposting.

## SCALABILITY
Proposed allocation: execution/ports.rs; api/queries.rs

Accept explicit resource budget and snapshot-bound continuation. Stable ordering includes unique tie-breaker; incomplete results carry scope and continuation. No fixed record ceilings or silent truncation. Runtime owns scheduling and backpressure.

## ACCOUNTING-AUTOMATION
Proposed allocation: temporal/continuous.rs; engine/recognition_identity.rs

Define semantic eligibility and stable occurrence identity independent of scheduler delivery ID. Revalidate policy, evidence and authority before submission. Missed occurrences are enumerated from authoritative schedule state; never invent a new identity on retry.

## INCREMENTAL-ACCOUNTING
Proposed allocation: temporal/continuous.rs; statements/definitions.rs

Track semantic dependency versions including fact, policy, evidence, rate, calculation contract and ledger snapshot. Invalidate transitive dependants; publish only coherent revision. Cache infrastructure remains external.

## COMPUTATIONAL-EFFICIENCY
Proposed allocation: engine/measurement_policy.rs; execution/ports.rs

Partition only independent semantic work; preserve exact arithmetic and explicit rounding at policy-defined boundaries. Use stable reduction order where required; delegate arithmetic to Common and only admitted unique compositions to Calculations. Cancellation cannot imply rollback of committed work.

## Obsolete wording corrected
- rust/crates/domains/accounting/docs/project_accounting/PROJECT-ACCOUNTING-DESIGN.md
- rust/crates/domains/accounting/docs/project_accounting/PROJECT-RECOGNITION.md
- rust/crates/domains/accounting/docs/project_accounting/PROJECT-MEASUREMENT.md
- rust/crates/domains/accounting/docs/project_accounting/PROJECT-WORK-IN-PROGRESS.md
- rust/crates/domains/accounting/docs/project_accounting/PROJECT-CONTRACT-ACCOUNTING.md
- rust/crates/domains/accounting/docs/project_accounting/PROJECT-FUNDING.md
- rust/crates/domains/accounting/docs/project_accounting/PROJECT-PROFITABILITY.md
- rust/crates/domains/accounting/docs/project_accounting/PROJECT-CONSOLIDATION.md
- rust/crates/domains/accounting/docs/project_accounting/PROJECT-FINANCIAL-STATEMENTS.md
- rust/crates/domains/accounting/docs/product_accounting/PRODUCT-ACCOUNTING-DESIGN.md
- rust/crates/domains/accounting/docs/product_accounting/PRODUCT-RECOGNITION.md
- rust/crates/domains/accounting/docs/product_accounting/PRODUCT-MEASUREMENT.md
- rust/crates/domains/accounting/docs/product_accounting/PRODUCT-LIFECYCLE-ACCOUNTING.md
- rust/crates/domains/accounting/docs/product_accounting/PRODUCT-REVENUE.md
- rust/crates/domains/accounting/docs/product_accounting/PRODUCT-COST-TREATMENT.md
- rust/crates/domains/accounting/docs/product_accounting/PRODUCT-PROFITABILITY.md
- rust/crates/domains/accounting/docs/product_accounting/PRODUCT-IMPAIRMENT.md
- rust/crates/domains/accounting/docs/product_accounting/PRODUCT-FINANCIAL-STATEMENTS.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-ACCOUNTING-DESIGN.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-ACCOUNTING-CONTRACT.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-POLICIES.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-CONSISTENCY.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-FINALITY.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-RECONCILIATION.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-CONSOLIDATION.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-SNAPSHOTS.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-RECOVERY.md
- rust/crates/domains/accounting/docs/distributed_accounting/OFFLINE-ACCOUNTING.md
- rust/crates/domains/accounting/docs/distributed_accounting/FEDERATED-ACCOUNTING.md
- rust/crates/domains/accounting/docs/distributed_accounting/ACCOUNTING-DATA-SOVEREIGNTY.md
- rust/crates/domains/accounting/docs/distributed_accounting/DISTRIBUTED-VERIFICATION.md
- rust/crates/domains/accounting/docs/accounting_perspectives/CONTRACT-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/PROGRAMME-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/FUND-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/GRANT-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/SERVICE-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/DEPARTMENTAL-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/BRANCH-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/SEGMENT-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/RESPONSIBILITY-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/INTERCOMPANY-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/JOINT-VENTURE-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/ACTIVITY-BASED-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/LIFECYCLE-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/PORTFOLIO-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/VALUE-CHAIN-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/ENVIRONMENTAL-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/SOCIAL-ACCOUNTING.md
- rust/crates/domains/accounting/docs/accounting_perspectives/MANAGEMENT-ACCOUNTING.md