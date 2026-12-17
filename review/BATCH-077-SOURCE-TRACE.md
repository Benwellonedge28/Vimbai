# Batch 077 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 076. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Exact CI gate evaluation | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Exact CI gate evaluation | [rust/crates/adapters/database/tests/postgres_store.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs) | 5a34b5158e04a62dd675b11dfde7d759894f8bb2 |
| Promotion and canary evidence | [.github/workflows/cd-staging.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-staging.yml) | c5f14247fcbb00f757ea5c4a7938ac4bcfb0648b |
| Promotion and canary evidence | [.github/workflows/cd-production.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml) | 2cc32c419b14c332994d193ca188509a45883159 |
| Durable database change and compatibility | [rust/crates/adapters/database/src/migrations.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/migrations.rs) | 8f8d74f87026729f440757ccd42bdedab2cdf265 |
| Durable database change and compatibility | [rust/crates/adapters/database/src/dump.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/dump.rs) | 460719f631875ef8d0f735d6a12f91d8787c3a35 |
| Hold, rollback, or roll-forward | [.github/workflows/cd-rollback.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-rollback.yml) | 74a3edd261f762ca6cef1e497818355f885df08f |
| Hold, rollback, or roll-forward | [.github/workflows/cd-production.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml) | 2cc32c419b14c332994d193ca188509a45883159 |
| Hold, rollback, or roll-forward | [rust/crates/domains/data/src/backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs) | 6881bcf863681d3e32d998e9c5644c944bbe2523 |
| Provenance, recovery, and private audit | [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) | 2eb54441c96cbe2806419e20522654f15f862eb8 |
| Provenance, recovery, and private audit | [.github/workflows/cd-production.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml) | 2cc32c419b14c332994d193ca188509a45883159 |
| Cross-owner release controls | [rust/crates/adapters/database/tests/postgres_store.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs) | 5a34b5158e04a62dd675b11dfde7d759894f8bb2 |
| Cross-owner release controls | [.github/workflows/cd-rollback.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-rollback.yml) | 74a3edd261f762ca6cef1e497818355f885df08f |
