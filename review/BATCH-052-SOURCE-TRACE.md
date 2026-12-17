# Batch 052 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 051. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Order and inventory holds | [rust/crates/domains/payments/src/pos.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs) | 52535a2b70d4059bdc9a0938462cbfff880f1788 |
| Order and inventory holds | [rust/crates/adapters/database/src/write.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/write.rs) | 04dc40e8ec93f7c924a1f380620931fb4ae7b1dd |
| Pick/pack, split issue and cancellation | [rust/crates/platform/events/src/events.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/events.rs) | 9f92a84ea3cb587419b38efb4333b9f07f62b102 |
| Pick/pack, split issue and cancellation | [rust/crates/adapters/database/src/journal_admission.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_admission.rs) | 55cef9dfd2b23203a041e7370e107d1e6f88bc9f |
| Pick/pack, split issue and cancellation | [rust/crates/domains/payments/src/pos.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs) | 52535a2b70d4059bdc9a0938462cbfff880f1788 |
| Commercial, AR, cost and recognition stages | [rust/crates/domains/invoicing/src/invoices.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs) | 335e05b4be96c757ee25c456bca5050f47399593 |
| Commercial, AR, cost and recognition stages | [rust/crates/domains/receivables/src/sales_ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/sales_ledger.rs) | e08addd3177de0591d7ebdab9902380b06384c83 |
| Commercial, AR, cost and recognition stages | [rust/crates/domains/accounting/src/revenue_recognition.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/revenue_recognition.rs) | a32435b6e21d9f6351c3a9052b122ceaac45dd79 |
| Client, API and offline custody | [apps/flutter/lib/core/api/amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart) | a923b849dc3a0eda132b72eaf01c600593eecaf8 |
| Client, API and offline custody | [apps/flutter/test/features/books/offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart) | 3ddb7f8207466f079a7d3a4a134689a6e8fced61 |
| Client, API and offline custody | [rust/crates/platform/offline-sync/src/sync.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/sync.rs) | 0cdf819f18d2d3b6d4271f3543609cdae732451d |
| Release and restart/readback qualification | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Release and restart/readback qualification | [rust/crates/adapters/database/tests/postgres_store.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs) | 5a34b5158e04a62dd675b11dfde7d759894f8bb2 |
| Release and restart/readback qualification | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Cross-owner fulfillment | [rust/crates/domains/reporting/src/reports.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/reports.rs) | 15ad171a4c4b1b28b2b6eff6e0dcb8dbc22833f1 |
| Cross-owner fulfillment | [rust/crates/domains/payments/src/pos.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs) | 52535a2b70d4059bdc9a0938462cbfff880f1788 |
| Cross-owner fulfillment | [rust/crates/adapters/database/src/replica_receipt.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/replica_receipt.rs) | 2697d66a3330c00bbe31d38e7dbc404c3421443e |
