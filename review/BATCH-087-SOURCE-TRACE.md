# Batch 087 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 086. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Expand and preserve | [rust/crates/adapters/database/src/migrations.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/migrations.rs) | 8f8d74f87026729f440757ccd42bdedab2cdf265 |
| Expand and preserve | [apps/flutter/lib/core/local_db/database_helper.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/local_db/database_helper.dart) | 0d2f8e5db6df3946df08719a03c4ddc4d4d062ac |
| Verified isolated restore | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Receipt lineage and cuts | [rust/apps/api-server/src/offline_staging.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/offline_staging.rs) | 6ca532024724583a0c6dd1f8fe0584cce0fa6976 |
| Receipt lineage and cuts | [rust/crates/kernel/ledger-services/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/lib.rs) | d9af690eb48b300fda781120eabd609e006bfd77 |
| Qualification and capability switches | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Qualification and capability switches | [rust/crates/adapters/database/tests/postgres_store.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs) | 5a34b5158e04a62dd675b11dfde7d759894f8bb2 |
| Compatible rollback and roll-forward | [.github/workflows/cd-rollback.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-rollback.yml) | 74a3edd261f762ca6cef1e497818355f885df08f |
| Compatible rollback and roll-forward | [rust/crates/adapters/database/src/migrations.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/migrations.rs) | 8f8d74f87026729f440757ccd42bdedab2cdf265 |
