# Batch 066 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 065. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Cross-Book correspondence and balance matching | [rust/crates/domains/accounting/src/intercompany.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/intercompany.rs) | e5a940b09b6e7def22565f1cef7a34a643f8a1a7 |
| Cross-Book correspondence and balance matching | [rust/crates/domains/receivables/src/sales_ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/sales_ledger.rs) | e08addd3177de0591d7ebdab9902380b06384c83 |
| Cross-Book correspondence and balance matching | [rust/crates/domains/payables/src/purchases_ledger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/purchases_ledger.rs) | 09370238ad9837788e6b59136d6009787599f39f |
| Independent settlement | [rust/crates/domains/banking/src/bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs) | d65bf5fb2b7a37bfc27dc43a9179c220147292fe |
| Independent settlement | [rust/crates/domains/accounting/src/bank_reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bank_reconciliation.rs) | eb83d71b98381be1e63e58aeea4a8fe6acb7a002 |
| Independent settlement | [rust/crates/kernel/ledger-services/src/state_machine.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs) | d190edff79aeff396e4b1fb5537d848d532a2e98 |
| Group-only consolidation | [rust/crates/domains/partnerships/src/groups.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/groups.rs) | b400637b3ec2f49c30a0d742628fa975bf23d3df |
| Group-only consolidation | [rust/apps/api-server/tests/groups_http.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/groups_http.rs) | 35465562f932c7e4983be0e3a618d8d4bf7a82f9 |
| Group-only consolidation | [rust/crates/domains/reporting/src/reports.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/reports.rs) | 15ad171a4c4b1b28b2b6eff6e0dcb8dbc22833f1 |
| Scoped evidence sharing | [rust/crates/domains/partnerships/src/groups.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/groups.rs) | b400637b3ec2f49c30a0d742628fa975bf23d3df |
| Scoped evidence sharing | [rust/crates/domains/security/src/ledger_security/period_access.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/ledger_security/period_access.rs) | 8487c7777dafd24e31993c09570cd85362f92d06 |
| Offline, restore, and release | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Offline, restore, and release | [rust/crates/adapters/database/src/dump.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/dump.rs) | 460719f631875ef8d0f735d6a12f91d8787c3a35 |
| Offline, restore, and release | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Cross-owner reconciliation controls | [rust/crates/domains/accounting/src/intercompany.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/intercompany.rs) | e5a940b09b6e7def22565f1cef7a34a643f8a1a7 |
| Cross-owner reconciliation controls | [rust/crates/domains/accounting/src/periods.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/periods.rs) | 2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3 |
