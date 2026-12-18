# Batch 072 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 071. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Source bytes, scoped dialect, and exact data | [rust/crates/domains/banking/src/bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs) | d65bf5fb2b7a37bfc27dc43a9179c220147292fe |
| Source bytes, scoped dialect, and exact data | [rust/apps/api-server/src/service_bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/service_bank_feed.rs) | f903db83cedfef6378d9ee36992a6de4fb19c088 |
| Deduplication and coverage | [rust/crates/domains/banking/src/bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs) | d65bf5fb2b7a37bfc27dc43a9179c220147292fe |
| Deduplication and coverage | [rust/crates/adapters/database/src/dump.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/dump.rs) | 460719f631875ef8d0f735d6a12f91d8787c3a35 |
| Corrections and statement checkpoints | [rust/crates/domains/banking/src/bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs) | d65bf5fb2b7a37bfc27dc43a9179c220147292fe |
| Corrections and statement checkpoints | [rust/crates/domains/accounting/src/periods.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/periods.rs) | 2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3 |
| Accounting reconciliation boundary | [rust/crates/domains/accounting/src/bank_reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bank_reconciliation.rs) | eb83d71b98381be1e63e58aeea4a8fe6acb7a002 |
| Accounting reconciliation boundary | [rust/crates/domains/banking/src/reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/reconciliation.rs) | 6aa6fca88271b16542739d3ea534923577620daa |
| Accounting reconciliation boundary | [rust/crates/domains/accounting/src/cashbook.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cashbook.rs) | 8e98c1e6add281662bbd5816cf65f3da6ed21677 |
| Offline, restore, and release | [rust/crates/platform/offline-sync/src/sync.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/sync.rs) | 0cdf819f18d2d3b6d4271f3543609cdae732451d |
| Offline, restore, and release | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Offline, restore, and release | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Cross-owner controls | [rust/crates/domains/banking/src/bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs) | d65bf5fb2b7a37bfc27dc43a9179c220147292fe |
| Cross-owner controls | [rust/crates/domains/accounting/src/bank_reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bank_reconciliation.rs) | eb83d71b98381be1e63e58aeea4a8fe6acb7a002 |
