# Batch 073 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 072. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Aging and receivable ownership | [rust/crates/domains/accounting/src/aged_receivables.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/aged_receivables.rs) | 481609d9dd466a7333b7026d89965cd94612cc61 |
| Aging and receivable ownership | [rust/crates/domains/receivables/src/doubtful.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/doubtful.rs) | 257767138becd7e89e7102fc70f744081bd5e1f1 |
| Allowance and approved write-off | [rust/crates/domains/accounting/src/bad_debts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bad_debts.rs) | 6869405c70bf1771731079bb436f81eea6e2c6ec |
| Allowance and approved write-off | [rust/crates/domains/accounting/src/doubtful_debts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/doubtful_debts.rs) | 61092bbbf86621edebf48b774bf6c572edd73ea6 |
| Allowance and approved write-off | [rust/crates/domains/accounting/src/periods.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/periods.rs) | 2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3 |
| Independent cash recovery | [rust/crates/domains/receivables/src/bad_debts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/bad_debts.rs) | c9daa1e55e7da172259f4f98a05b86a9c8ae2c29 |
| Independent cash recovery | [rust/crates/domains/banking/src/bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs) | d65bf5fb2b7a37bfc27dc43a9179c220147292fe |
| Independent cash recovery | [rust/crates/domains/accounting/src/bank_reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bank_reconciliation.rs) | eb83d71b98381be1e63e58aeea4a8fe6acb7a002 |
| Reporting and audit snapshots | [rust/crates/domains/accounting/src/aged_receivables.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/aged_receivables.rs) | 481609d9dd466a7333b7026d89965cd94612cc61 |
| Reporting and audit snapshots | [rust/crates/domains/reporting/src/reports.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/reports.rs) | 15ad171a4c4b1b28b2b6eff6e0dcb8dbc22833f1 |
| Offline, restoration, and release | [rust/crates/platform/offline-sync/src/sync.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/sync.rs) | 0cdf819f18d2d3b6d4271f3543609cdae732451d |
| Offline, restoration, and release | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Offline, restoration, and release | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Cross-owner controls | [rust/crates/domains/accounting/src/bad_debts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bad_debts.rs) | 6869405c70bf1771731079bb436f81eea6e2c6ec |
| Cross-owner controls | [rust/crates/kernel/ledger-services/src/state_machine.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs) | d190edff79aeff396e4b1fb5537d848d532a2e98 |
