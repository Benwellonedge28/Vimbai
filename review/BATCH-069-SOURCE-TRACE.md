# Batch 069 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 068. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Job order and cost inputs | [rust/crates/domains/costing/src/job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/job_costing.rs) | 0627d423e83108d82f08dce8eb109f2b9109c6af |
| Job order and cost inputs | [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md) | 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f |
| Inventory movement and WIP lineage | [rust/crates/domains/assets/src/inventory.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/inventory.rs) | 77c955ec1df552491d583cafdcb2c4235c9e56d1 |
| Inventory movement and WIP lineage | [rust/crates/domains/accounting/src/stock_adjustments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/stock_adjustments.rs) | fa4a512e67644b91d6e5783b4fa53255cbba3dcf |
| Exact allocation and accounting seam | [rust/crates/domains/costing/src/cost_calculations.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/cost_calculations.rs) | a5f3f26a3b9ce5b6521ca3d2b40e28177a67a6ad |
| Exact allocation and accounting seam | [rust/crates/domains/costing/src/job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/job_costing.rs) | 0627d423e83108d82f08dce8eb109f2b9109c6af |
| Exact allocation and accounting seam | [rust/crates/domains/costing/src/basis_apportionment.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/basis_apportionment.rs) | fb63f1a0b27fa15d5789731628611e28a5be899f |
| Exact allocation and accounting seam | [rust/crates/kernel/ledger-services/src/state_machine.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs) | d190edff79aeff396e4b1fb5537d848d532a2e98 |
| Quality decisions and rework | [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md) | 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f |
| Quality decisions and rework | [rust/crates/platform/documents/src/documents.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/src/documents.rs) | 8e0e4e1da24fc29f0ba169a6d399ed9d833cd81b |
| Offline, recovery, and release | [rust/crates/platform/offline-sync/src/sync.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/sync.rs) | 0cdf819f18d2d3b6d4271f3543609cdae732451d |
| Offline, recovery, and release | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Offline, recovery, and release | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Cross-owner controls | [rust/crates/domains/costing/src/job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/job_costing.rs) | 0627d423e83108d82f08dce8eb109f2b9109c6af |
| Cross-owner controls | [rust/crates/domains/accounting/src/periods.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/periods.rs) | 2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3 |
