# Batch 055 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 054. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Provider claim and event lineage | [rust/crates/domains/payments/src/pos.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs) | 52535a2b70d4059bdc9a0938462cbfff880f1788 |
| Provider claim and event lineage | [rust/crates/domains/banking/src/bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs) | d65bf5fb2b7a37bfc27dc43a9179c220147292fe |
| Bank debit and recovery matching | [rust/crates/domains/banking/src/reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/reconciliation.rs) | 6aa6fca88271b16542739d3ea534923577620daa |
| Bank debit and recovery matching | [rust/crates/domains/accounting/src/bank_reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bank_reconciliation.rs) | eb83d71b98381be1e63e58aeea4a8fe6acb7a002 |
| Bank debit and recovery matching | [rust/crates/platform/integrations/src/graphql.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs) | 576487b840a52e5916ffa0bc81c1fade6450eb32 |
| Accounting, AR and Ledger boundaries | [rust/crates/domains/accounting/src/cashbook.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cashbook.rs) | 8e98c1e6add281662bbd5816cf65f3da6ed21677 |
| Accounting, AR and Ledger boundaries | [rust/crates/kernel/ledger-services/src/state_machine.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs) | d190edff79aeff396e4b1fb5537d848d532a2e98 |
| Accounting, AR and Ledger boundaries | [rust/crates/domains/receivables/src/sales_ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/sales_ledger.rs) | e08addd3177de0591d7ebdab9902380b06384c83 |
| Accounting, AR and Ledger boundaries | [rust/crates/domains/reporting/src/reports.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/reports.rs) | 15ad171a4c4b1b28b2b6eff6e0dcb8dbc22833f1 |
| Case UI, API and offline evidence | [rust/crates/domains/payments/src/pos.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs) | 52535a2b70d4059bdc9a0938462cbfff880f1788 |
| Case UI, API and offline evidence | [apps/flutter/lib/core/api/amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart) | a923b849dc3a0eda132b72eaf01c600593eecaf8 |
| Case UI, API and offline evidence | [apps/flutter/test/features/books/offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart) | 3ddb7f8207466f079a7d3a4a134689a6e8fced61 |
| Qualification and isolated recovery | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Qualification and isolated recovery | [rust/crates/adapters/database/tests/postgres_store.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs) | 5a34b5158e04a62dd675b11dfde7d759894f8bb2 |
| Qualification and isolated recovery | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Original and successor evidence | [rust/crates/domains/reporting/src/reports.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/reports.rs) | 15ad171a4c4b1b28b2b6eff6e0dcb8dbc22833f1 |
| Original and successor evidence | [rust/crates/domains/banking/src/bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs) | d65bf5fb2b7a37bfc27dc43a9179c220147292fe |
| Original and successor evidence | [rust/crates/adapters/database/src/replica_receipt.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/replica_receipt.rs) | 2697d66a3330c00bbe31d38e7dbc404c3421443e |
