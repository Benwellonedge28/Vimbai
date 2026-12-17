# Batch 094 Rust source companion coverage

**Batch 100 reconciliation.** Latest follow-up: Batch 100 fills the final 36 gaps, bringing exact matching coverage to 1,201 of 1,201. See [xtask companion coverage](BATCH-100-CALCULATIONS-COVERAGE.md).

**Batch 099 reconciliation.** Latest follow-up: Batch 099 fills 47 gaps, bringing exact matching coverage to 1,165 of 1,201. See [xtask companion coverage](BATCH-099-CALCULATIONS-COVERAGE.md).

**Batch 098 reconciliation.** Latest follow-up: Batch 098 fills 42 gaps, bringing exact matching coverage to 1,118 of 1,201. See [xtask companion coverage](BATCH-098-CALCULATIONS-COVERAGE.md).

**Batch 097 reconciliation.** Latest follow-up: Batch 097 fills 44 gaps, bringing exact matching coverage to 1,076 of 1,201. See [xtask companion coverage](BATCH-097-CALCULATIONS-COVERAGE.md).

**Batch 096 reconciliation.** Latest follow-up: Batch 096 fills 32 Calculations gaps, bringing exact matching coverage to 1,032 of 1,201. See [xtask companion coverage](BATCH-096-CALCULATIONS-COVERAGE.md).

**Batch 095 reconciliation.** This remains the Batch 094 snapshot. Batch 095 fills 43 of its gaps, all from xtask, leaving 201 other exact-path gaps at the same verified pin. See [xtask companion coverage](BATCH-095-XTASK-COVERAGE.md).

Baseline: [pinned Vimbai commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d). Scanned 24 recursive pages, all with the same pin and total, covering 2,346 tree entries and 2,058 blobs under `rust/`. Scope includes regular .rs files under that prefix, including test targets and source not yet mapped to a compiled workspace target. No claims about paths outside rust/.

| Metric | Count |
|---|---:|
| Verified Rust source paths | 1,201 |
| Exact .rs.md archive companions before this batch | 949 |
| New source-read companions added | 8 |
| Exact companions after changes | 957 |
| Still missing this exact companion path | 244 |
| Exact archive companions unmatched at pin | 0 |

Exact indicates a path match, not a semantic review of all 957 companions. A missing exact path is a queue item; another design may describe the behavior. The tree returned no co-located .rs.md paths at the pin; these companions are in the archive, not committed in GitHub. Tests and compilation NotRun.

Recommended next gap queue: finish the remaining xtask source/test units relevant to release and verification; then reconcile Calculations companions by module, keeping Common and Calculations implementation untouched. Do not alter or replace the existing design of a crate to improve a path metric.

## Grouped scope

| Prefix | Source files | Exact before | Exact after | Still no exact companion |
|---|---:|---:|---:|---:|
| `rust/apps/api-server` | 106 | 106 | 106 | 0 |
| `rust/apps/local-runtime` | 2 | 2 | 2 | 0 |
| `rust/apps/store-move` | 4 | 4 | 4 | 0 |
| `rust/apps/sync-server` | 3 | 3 | 3 | 0 |
| `rust/apps/worker` | 4 | 4 | 4 | 0 |
| `rust/crates/adapters/database` | 42 | 42 | 42 | 0 |
| `rust/crates/adapters/gateway` | 3 | 3 | 3 | 0 |
| `rust/crates/adapters/wire` | 3 | 3 | 3 | 0 |
| `rust/crates/application` | 4 | 4 | 4 | 0 |
| `rust/crates/calculations` | 179 | 0 | 0 | 179 |
| `rust/crates/common` | 14 | 0 | 0 | 14 |
| `rust/crates/domains/accounting` | 44 | 44 | 44 | 0 |
| `rust/crates/domains/analytics` | 2 | 2 | 2 | 0 |
| `rust/crates/domains/assets` | 16 | 16 | 16 | 0 |
| `rust/crates/domains/audit` | 4 | 4 | 4 | 0 |
| `rust/crates/domains/automation` | 9 | 9 | 9 | 0 |
| `rust/crates/domains/banking` | 6 | 6 | 6 | 0 |
| `rust/crates/domains/budgeting` | 13 | 13 | 13 | 0 |
| `rust/crates/domains/compliance` | 5 | 5 | 5 | 0 |
| `rust/crates/domains/costing` | 9 | 9 | 9 | 0 |
| `rust/crates/domains/data` | 4 | 4 | 4 | 0 |
| `rust/crates/domains/equity` | 14 | 14 | 14 | 0 |
| `rust/crates/domains/finance` | 12 | 12 | 12 | 0 |
| `rust/crates/domains/identity` | 2 | 2 | 2 | 0 |
| `rust/crates/domains/invoicing` | 4 | 4 | 4 | 0 |
| `rust/crates/domains/multimodal` | 2 | 2 | 2 | 0 |
| `rust/crates/domains/npo` | 3 | 3 | 3 | 0 |
| `rust/crates/domains/partnerships` | 7 | 7 | 7 | 0 |
| `rust/crates/domains/payables` | 3 | 3 | 3 | 0 |
| `rust/crates/domains/payments` | 2 | 2 | 2 | 0 |
| `rust/crates/domains/payroll` | 2 | 2 | 2 | 0 |
| `rust/crates/domains/receivables` | 6 | 6 | 6 | 0 |
| `rust/crates/domains/reporting` | 5 | 5 | 5 | 0 |
| `rust/crates/domains/security` | 511 | 511 | 511 | 0 |
| `rust/crates/domains/taxation` | 5 | 5 | 5 | 0 |
| `rust/crates/domains/treasury` | 14 | 14 | 14 | 0 |
| `rust/crates/domains/workflow` | 4 | 4 | 4 | 0 |
| `rust/crates/kernel/ledger-core` | 5 | 5 | 5 | 0 |
| `rust/crates/kernel/ledger-services` | 6 | 6 | 6 | 0 |
| `rust/crates/platform/access-control` | 13 | 13 | 13 | 0 |
| `rust/crates/platform/admin` | 2 | 2 | 2 | 0 |
| `rust/crates/platform/alerts` | 2 | 2 | 2 | 0 |
| `rust/crates/platform/cache` | 2 | 2 | 2 | 0 |
| `rust/crates/platform/documents` | 2 | 2 | 2 | 0 |
| `rust/crates/platform/events` | 5 | 5 | 5 | 0 |
| `rust/crates/platform/identity` | 21 | 21 | 21 | 0 |
| `rust/crates/platform/integrations` | 2 | 2 | 2 | 0 |
| `rust/crates/platform/notifications` | 2 | 2 | 2 | 0 |
| `rust/crates/platform/offline-sync` | 3 | 3 | 3 | 0 |
| `rust/crates/platform/tenancy` | 3 | 3 | 3 | 0 |
| `rust/crates/platform/webhooks` | 2 | 2 | 2 | 0 |
| `rust/tests` | 8 | 0 | 0 | 8 |
| `rust/xtask` | 51 | 0 | 8 | 43 |

See the [per-file register](BATCH-094-RUST-FILE-REGISTER.md) and [qualification contracts](BATCH-094-COVERAGE-GATES.md).
