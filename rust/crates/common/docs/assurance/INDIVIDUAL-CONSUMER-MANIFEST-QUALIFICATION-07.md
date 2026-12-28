# Individual consumer manifest qualification 07 — Batch 199

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Fresh manifest inspection only; no source imports or Cargo execution.

## `vimbai_api`

- [Manifest](https://github.com/Benwellonedge28/Vimbai/blob/20489782b237c1f0b01303cb5a7a3be3f03eb7d7/rust/apps/api-server/Cargo.toml), blob `406337ae7258f28fe4bc952e43a6755016048683`.
- Common alias `common`, dependency kind `normal`, no explicit Common feature override.
- Other declarations: Axum websocket, Tokio, Bridge and numerous domains.
- Proposed acceptance: Reject malformed numeric lexemes before dispatch; verify streamed output equals qualified nonstreamed output.
- Required evidence: source import inventory including aliases, resolved target/features, baseline and candidate Rust logs, fixture digests, independent review. Open.

## `vimbai_bridge`

- [Manifest](https://github.com/Benwellonedge28/Vimbai/blob/20489782b237c1f0b01303cb5a7a3be3f03eb7d7/rust/crates/adapters/wire/Cargo.toml), blob `11294fc89389081140190e2c94ea960ca08fa23a`.
- Common alias `vimbai_common`, dependency kind `normal`, no explicit Common feature override.
- Other declarations: BigDecimal 0.4 with serde; calculation packages.
- Proposed acceptance: Roundtrip forty-digit amounts; distinguish missing/null/invalid/zero; enforce schema-specific six decimal policy.
- Required evidence: source import inventory including aliases, resolved target/features, baseline and candidate Rust logs, fixture digests, independent review. Open.

## `vimbai_financial_integrity`

- [Manifest](https://github.com/Benwellonedge28/Vimbai/blob/20489782b237c1f0b01303cb5a7a3be3f03eb7d7/rust/tests/financial-integrity/Cargo.toml), blob `bbb77175b97054c1f2e3d387dff47c4752091f97`.
- Common alias `vimbai_common`, dependency kind `dev`, no explicit Common feature override.
- Other declarations: Ledger Core, Accounting, Store, Treasury, Costing test dependencies.
- Proposed acceptance: Independent oracle verifies balanced postings and signed conservation; do not weaken kernel tests.
- Required evidence: source import inventory including aliases, resolved target/features, baseline and candidate Rust logs, fixture digests, independent review. Open.

## `vimbai_scale`

- [Manifest](https://github.com/Benwellonedge28/Vimbai/blob/20489782b237c1f0b01303cb5a7a3be3f03eb7d7/rust/tests/scale/Cargo.toml), blob `45ee6640a6d605bbeead8cc4212dead46e1b7182`.
- Common alias `vimbai_common`, dependency kind `normal`, no explicit Common feature override.
- Other declarations: Ledger Core and Store; publish=false.
- Proposed acceptance: Verify forty-digit amounts and concurrent writers with caller budgets; record peak memory and latency.
- Required evidence: source import inventory including aliases, resolved target/features, baseline and candidate Rust logs, fixture digests, independent review. Open.

## `vimbai_store`

- [Manifest](https://github.com/Benwellonedge28/Vimbai/blob/20489782b237c1f0b01303cb5a7a3be3f03eb7d7/rust/crates/adapters/database/Cargo.toml), blob `35d90cc6c2755b22a17c1848ec67758b1663deef`.
- Common alias `vimbai_common`, dependency kind `normal`, no explicit Common feature override.
- Other declarations: Ledger Core, neo4j 0.2, rusqlite 0.42.0 bundled, postgres 0.19.
- Proposed acceptance: Roundtrip exact amounts on each qualified backend; rollback and restart preserve committed facts.
- Required evidence: source import inventory including aliases, resolved target/features, baseline and candidate Rust logs, fixture digests, independent review. Open.

## `vimbai_sync`

- [Manifest](https://github.com/Benwellonedge28/Vimbai/blob/20489782b237c1f0b01303cb5a7a3be3f03eb7d7/rust/apps/sync-server/Cargo.toml), blob `b81fc05a9e7efdad9ba99fbc759276e8d9365318`.
- Common alias `common`, dependency kind `normal`, no explicit Common feature override.
- Other declarations: API, SSO, Gateway, Tokio, serde_json preserve_order.
- Proposed acceptance: Reordered or repeated delivery preserves canonical evidence; conflicting identities remain explicit.
- Required evidence: source import inventory including aliases, resolved target/features, baseline and candidate Rust logs, fixture digests, independent review. Open.

## `vimbai_worker`

- [Manifest](https://github.com/Benwellonedge28/Vimbai/blob/20489782b237c1f0b01303cb5a7a3be3f03eb7d7/rust/apps/worker/Cargo.toml), blob `e6d374a14f4ddcc81a28390597ea419dcac477d4`.
- Common alias `common`, dependency kind `normal`, no explicit Common feature override.
- Other declarations: Automation, Automation Hands, Notifications, Offline Sync, Store.
- Proposed acceptance: Crash before/after commit and retry must not duplicate durable effects; verify actual claim protocol.
- Required evidence: source import inventory including aliases, resolved target/features, baseline and candidate Rust logs, fixture digests, independent review. Open.

## Collective boundaries
Common supplies values and pure primitives; API/Bridge own transport/schema, Store owns persistence, Sync owns distribution, Worker owns execution, independent suites own verification. No reverse dependencies. Store backend selection and worker crash guarantees require source and runtime evidence.

Seven new identities match the lockfile; historical heading format prevents automated collective uniqueness certification in this run.
