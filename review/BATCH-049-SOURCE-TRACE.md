# Batch 049 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 048. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Purchase terms and split delivery | [rust/crates/domains/payables/src/purchases_ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/purchases_ledger.rs) | 09370238ad9837788e6b59136d6009787599f39f |
| Purchase terms and split delivery | [rust/crates/domains/accounting/src/stock_adjustments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/stock_adjustments.rs) | fa4a512e67644b91d6e5783b4fa53255cbba3dcf |
| Warehouse receipt, inspection and costing | [rust/crates/domains/accounting/src/stock_adjustments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/stock_adjustments.rs) | fa4a512e67644b91d6e5783b4fa53255cbba3dcf |
| Warehouse receipt, inspection and costing | [rust/crates/domains/costing/src/job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/job_costing.rs) | 0627d423e83108d82f08dce8eb109f2b9109c6af |
| Warehouse receipt, inspection and costing | [rust/crates/adapters/database/src/write.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/write.rs) | 04dc40e8ec93f7c924a1f380620931fb4ae7b1dd |
| Supplier bill matching and AP | [rust/crates/domains/payables/src/purchases_ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/purchases_ledger.rs) | 09370238ad9837788e6b59136d6009787599f39f |
| Supplier bill matching and AP | [rust/crates/domains/accounting/src/aged_payables.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/aged_payables.rs) | 3fef8e2e869429c3f90879d161bd04042d398a0d |
| Supplier bill matching and AP | [rust/crates/domains/accounting/src/accruals.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/accruals.rs) | 7ab40d83ff61a2f4c4705271742092f341391c69 |
| Capture, offline client and API | [rust/apps/api-server/tests/payables_http.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/payables_http.rs) | 8b507019ce21936495348483dbb03bc31a331917 |
| Capture, offline client and API | [apps/flutter/lib/core/api/amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart) | a923b849dc3a0eda132b72eaf01c600593eecaf8 |
| Capture, offline client and API | [apps/flutter/test/features/books/offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart) | 3ddb7f8207466f079a7d3a4a134689a6e8fced61 |
| Qualification, recovery and CI | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Qualification, recovery and CI | [rust/crates/adapters/database/tests/postgres_store.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs) | 5a34b5158e04a62dd675b11dfde7d759894f8bb2 |
| Qualification, recovery and CI | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Cross-owner proof | [rust/crates/domains/payables/src/purchases_ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/purchases_ledger.rs) | 09370238ad9837788e6b59136d6009787599f39f |
| Cross-owner proof | [rust/crates/kernel/ledger-services/src/state_machine.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs) | d190edff79aeff396e4b1fb5537d848d532a2e98 |
| Cross-owner proof | [rust/crates/domains/banking/src/reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/reconciliation.rs) | 6aa6fca88271b16542739d3ea534923577620daa |
