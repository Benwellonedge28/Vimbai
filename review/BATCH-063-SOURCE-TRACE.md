# Batch 063 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 062. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Source artifact and identity mapping | [rust/crates/adapters/database/src/dump.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/dump.rs) | 460719f631875ef8d0f735d6a12f91d8787c3a35 |
| Source artifact and identity mapping | [rust/crates/adapters/database/src/migrations.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/migrations.rs) | 8f8d74f87026729f440757ccd42bdedab2cdf265 |
| Opening subledgers and later settlement | [rust/crates/domains/accounting/src/aged_receivables.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/aged_receivables.rs) | 481609d9dd466a7333b7026d89965cd94612cc61 |
| Opening subledgers and later settlement | [rust/crates/domains/accounting/src/aged_payables.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/aged_payables.rs) | 3fef8e2e869429c3f90879d161bd04042d398a0d |
| Opening subledgers and later settlement | [rust/crates/domains/banking/src/bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs) | d65bf5fb2b7a37bfc27dc43a9179c220147292fe |
| Opening journal and durable proof | [rust/crates/domains/accounting/src/opening_balances.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/opening_balances.rs) | 14bc686177f32611d599052182b4cf9d92708632 |
| Opening journal and durable proof | [rust/crates/kernel/ledger-services/src/state_machine.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs) | d190edff79aeff396e4b1fb5537d848d532a2e98 |
| Shadow validation and migration cutover | [rust/crates/adapters/database/src/dump.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/dump.rs) | 460719f631875ef8d0f735d6a12f91d8787c3a35 |
| Shadow validation and migration cutover | [rust/crates/domains/accounting/src/periods.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/periods.rs) | 2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3 |
| Shadow validation and migration cutover | [rust/crates/platform/offline-sync/src/sync.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/sync.rs) | 0cdf819f18d2d3b6d4271f3543609cdae732451d |
| Recovery, API, and release | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Recovery, API, and release | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Recovery, API, and release | [rust/crates/adapters/database/tests/postgres_store.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs) | 5a34b5158e04a62dd675b11dfde7d759894f8bb2 |
| Cross-owner controls | [rust/crates/domains/accounting/src/opening_balances.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/opening_balances.rs) | 14bc686177f32611d599052182b4cf9d92708632 |
| Cross-owner controls | [rust/crates/adapters/database/src/dump.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/dump.rs) | 460719f631875ef8d0f735d6a12f91d8787c3a35 |
