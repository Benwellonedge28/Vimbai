# Batch 080 operation and acceptance register

64 authored operation contracts, 768 derived synthetic acceptance cases. All NotRun. See [acceptance method](BATCH-080-ACCEPTANCE-METHOD.md), [implementation handoff](BATCH-080-ACCRUAL-REVERSAL-HANDOFF.md), [source trace](BATCH-080-SOURCE-TRACE.md) and [reconciliation](BATCH-080-RECONCILIATION.md).

## Period cutoff and estimation

| Authored contract | Acceptance IDs |
|---|---|
| [Service eligibility](batch-080-operations/cut/service-eligibility.md) | B080-cut-service-eligibility-01 through -12 |
| [Spanning service](batch-080-operations/cut/spanning-service.md) | B080-cut-spanning-service-01 through -12 |
| [Boundary date mapping](batch-080-operations/cut/boundary-date-mapping.md) | B080-cut-boundary-date-mapping-01 through -12 |
| [Identity reservation](batch-080-operations/cut/identity-reservation.md) | B080-cut-identity-reservation-01 through -12 |
| [Estimate provenance](batch-080-operations/cut/estimate-provenance.md) | B080-cut-estimate-provenance-01 through -12 |
| [Estimate revision](batch-080-operations/cut/estimate-revision.md) | B080-cut-estimate-revision-01 through -12 |
| [Estimate approval](batch-080-operations/cut/estimate-approval.md) | B080-cut-estimate-approval-01 through -12 |
| [Expense posting](batch-080-operations/cut/expense-posting.md) | B080-cut-expense-posting-01 through -12 |
| [Tax boundary](batch-080-operations/cut/tax-boundary.md) | B080-cut-tax-boundary-01 through -12 |
| [Book currency](batch-080-operations/cut/book-currency.md) | B080-cut-book-currency-01 through -12 |
| [Cost dimension validity](batch-080-operations/cut/cost-dimension-validity.md) | B080-cut-cost-dimension-validity-01 through -12 |
| [Zero estimate](batch-080-operations/cut/zero-estimate.md) | B080-cut-zero-estimate-01 through -12 |
| [Cut completeness](batch-080-operations/cut/cut-completeness.md) | B080-cut-cut-completeness-01 through -12 |
| [Protected late evidence](batch-080-operations/cut/protected-late-evidence.md) | B080-cut-protected-late-evidence-01 through -12 |

## Exact protected contra and recovery

| Authored contract | Acceptance IDs |
|---|---|
| [Reversal intent](batch-080-operations/reverse/reversal-intent.md) | B080-reverse-reversal-intent-01 through -12 |
| [Contra creation](batch-080-operations/reverse/contra-creation.md) | B080-reverse-contra-creation-01 through -12 |
| [Currency fidelity](batch-080-operations/reverse/currency-fidelity.md) | B080-reverse-currency-fidelity-01 through -12 |
| [Original verification](batch-080-operations/reverse/original-verification.md) | B080-reverse-original-verification-01 through -12 |
| [Uniqueness guard](batch-080-operations/reverse/uniqueness-guard.md) | B080-reverse-uniqueness-guard-01 through -12 |
| [Period fence race](batch-080-operations/reverse/period-fence-race.md) | B080-reverse-period-fence-race-01 through -12 |
| [Lost acknowledgement](batch-080-operations/reverse/lost-acknowledgement.md) | B080-reverse-lost-acknowledgement-01 through -12 |
| [Replay date mismatch](batch-080-operations/reverse/replay-date-mismatch.md) | B080-reverse-replay-date-mismatch-01 through -12 |
| [Fallback marker missing](batch-080-operations/reverse/fallback-marker-missing.md) | B080-reverse-fallback-marker-missing-01 through -12 |
| [Multiple historical reversal matches](batch-080-operations/reverse/multiple-historical-reversal-matches.md) | B080-reverse-multiple-historical-reversal-matches-01 through -12 |
| [Prepayment route preservation](batch-080-operations/reverse/prepayment-route-preservation.md) | B080-reverse-prepayment-route-preservation-01 through -12 |
| [Scheduled cancel](batch-080-operations/reverse/scheduled-cancel.md) | B080-reverse-scheduled-cancel-01 through -12 |
| [Reversal without bill](batch-080-operations/reverse/reversal-without-bill.md) | B080-reverse-reversal-without-bill-01 through -12 |
| [Distinct new coverage accrual](batch-080-operations/reverse/distinct-new-coverage-accrual.md) | B080-reverse-distinct-new-coverage-accrual-01 through -12 |

## Bill identity and coverage

| Authored contract | Acceptance IDs |
|---|---|
| [Supplier bill identity](batch-080-operations/bill/supplier-bill-identity.md) | B080-bill-supplier-bill-identity-01 through -12 |
| [Service-line linkage](batch-080-operations/bill/service-line-linkage.md) | B080-bill-service-line-linkage-01 through -12 |
| [Bill admission](batch-080-operations/bill/bill-admission.md) | B080-bill-bill-admission-01 through -12 |
| [Bill journal](batch-080-operations/bill/bill-journal.md) | B080-bill-bill-journal-01 through -12 |
| [Estimate overlap exception](batch-080-operations/bill/estimate-overlap-exception.md) | B080-bill-estimate-overlap-exception-01 through -12 |
| [Invoice tax isolation](batch-080-operations/bill/invoice-tax-isolation.md) | B080-bill-invoice-tax-isolation-01 through -12 |
| [Bill without estimate](batch-080-operations/bill/bill-without-estimate.md) | B080-bill-bill-without-estimate-01 through -12 |
| [Bill before reversal](batch-080-operations/bill/bill-before-reversal.md) | B080-bill-bill-before-reversal-01 through -12 |
| [No settlement inference](batch-080-operations/bill/no-settlement-inference.md) | B080-bill-no-settlement-inference-01 through -12 |
| [Supplier credit correction](batch-080-operations/bill/supplier-credit-correction.md) | B080-bill-supplier-credit-correction-01 through -12 |
| [Retail cash receipt exclusion](batch-080-operations/bill/retail-cash-receipt-exclusion.md) | B080-bill-retail-cash-receipt-exclusion-01 through -12 |
| [Supplier identity migration](batch-080-operations/bill/supplier-identity-migration.md) | B080-bill-supplier-identity-migration-01 through -12 |

## Read snapshots and interim states

| Authored contract | Acceptance IDs |
|---|---|
| [P1 closed report](batch-080-operations/report/p1-closed-report.md) | B080-report-p1-closed-report-01 through -12 |
| [Reversal only view](batch-080-operations/report/reversal-only-view.md) | B080-report-reversal-only-view-01 through -12 |
| [Bill only view](batch-080-operations/report/bill-only-view.md) | B080-report-bill-only-view-01 through -12 |
| [Both receipts view](batch-080-operations/report/both-receipts-view.md) | B080-report-both-receipts-view-01 through -12 |
| [Variance as separate metric](batch-080-operations/report/variance-as-separate-metric.md) | B080-report-variance-as-separate-metric-01 through -12 |
| [Independent as-of cuts](batch-080-operations/report/independent-as-of-cuts.md) | B080-report-independent-as-of-cuts-01 through -12 |
| [Pending amount class](batch-080-operations/report/pending-amount-class.md) | B080-report-pending-amount-class-01 through -12 |
| [Cash unaffected witness](batch-080-operations/report/cash-unaffected-witness.md) | B080-report-cash-unaffected-witness-01 through -12 |
| [Scoped drill-down](batch-080-operations/report/scoped-drill-down.md) | B080-report-scoped-drill-down-01 through -12 |
| [Rendering exactness](batch-080-operations/report/rendering-exactness.md) | B080-report-rendering-exactness-01 through -12 |
| [Report publish identity](batch-080-operations/report/report-publish-identity.md) | B080-report-report-publish-identity-01 through -12 |
| [Legacy creditor summary boundary](batch-080-operations/report/legacy-creditor-summary-boundary.md) | B080-report-legacy-creditor-summary-boundary-01 through -12 |

## Compatibility and migration

| Authored contract | Acceptance IDs |
|---|---|
| [Legacy archive inventory](batch-080-operations/migrate/legacy-archive-inventory.md) | B080-migrate-legacy-archive-inventory-01 through -12 |
| [Marked reversed only](batch-080-operations/migrate/marked-reversed-only.md) | B080-migrate-marked-reversed-only-01 through -12 |
| [Unmarked reversed journal](batch-080-operations/migrate/unmarked-reversed-journal.md) | B080-migrate-unmarked-reversed-journal-01 through -12 |
| [Legacy chart migration](batch-080-operations/migrate/legacy-chart-migration.md) | B080-migrate-legacy-chart-migration-01 through -12 |
| [Legacy dates](batch-080-operations/migrate/legacy-dates.md) | B080-migrate-legacy-dates-01 through -12 |
| [Original identity conflict](batch-080-operations/migrate/original-identity-conflict.md) | B080-migrate-original-identity-conflict-01 through -12 |
| [Offline proposal](batch-080-operations/migrate/offline-proposal.md) | B080-migrate-offline-proposal-01 through -12 |
| [Mixed backend capability](batch-080-operations/migrate/mixed-backend-capability.md) | B080-migrate-mixed-backend-capability-01 through -12 |
| [Dual-read evidence](batch-080-operations/migrate/dual-read-evidence.md) | B080-migrate-dual-read-evidence-01 through -12 |
| [Rollback after a posted effect](batch-080-operations/migrate/rollback-after-a-posted-effect.md) | B080-migrate-rollback-after-a-posted-effect-01 through -12 |
| [Fixture coverage release](batch-080-operations/migrate/fixture-coverage-release.md) | B080-migrate-fixture-coverage-release-01 through -12 |
| [Per-file policy gate](batch-080-operations/migrate/per-file-policy-gate.md) | B080-migrate-per-file-policy-gate-01 through -12 |
