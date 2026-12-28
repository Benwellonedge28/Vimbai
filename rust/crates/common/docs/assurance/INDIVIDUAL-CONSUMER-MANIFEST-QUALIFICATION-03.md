# Individual consumer manifest qualification 03 — Batch 195

Pinned commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Eight retrieved manifests; all declare Common and Store via relative paths, and workspace serde_json. No Common feature override. NPO additionally declares serde_json as dev dependency; Payments declares serde 1 with derive. NPO and Payments specify version 0.1.0 and edition 2021 directly.

## vimbai_service_data

- Manifest: `rust/crates/domains/data/Cargo.toml`
- Git blob: `de7a47f017a7b07a6dc63fa2fe1b8fce3cbd594d`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Canonical encoding and classification. Domain retains: Warehouse and ETL.
- Acceptance: Reject malformed facts; preserve original payload and edition through replay.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_equity

- Manifest: `rust/crates/domains/equity/Cargo.toml`
- Git blob: `dde0459bd9b7319541ff88c0193bc4d3370166e8`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: vimbai_ledger_services.
- Proposed provider: Money and instrument semantics. Domain retains: Equity movements.
- Acceptance: Reconcile signed movements to authoritative ledger references; no duplicate posting.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_finance

- Manifest: `rust/crates/domains/finance/Cargo.toml`
- Git blob: `443b3da7ee2ea8718ce5824db1f8708ee9603fe1`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Actuarial and contractual mathematics. Domain retains: Claims settlement.
- Acceptance: Missing policy evidence must not become zero settlement.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_invoicing

- Manifest: `rust/crates/domains/invoicing/Cargo.toml`
- Git blob: `efaeb535e88a13d4311be80c87f29a0fa9c69a26`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Money, quantities and calendar. Domain retains: Billing lifecycle.
- Acceptance: Verify exact line totals and explicit rounding residuals.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_npo

- Manifest: `rust/crates/domains/npo/Cargo.toml`
- Git blob: `eefd692329ffdae2e3461db16b1254e584392e49`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: vimbai_service_offline_sync.
- Proposed provider: Classification and Money. Domain retains: Organisation operations.
- Acceptance: Replay offline facts without changing identities or duplicating records.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_partnerships

- Manifest: `rust/crates/domains/partnerships/Cargo.toml`
- Git blob: `930d18716e5dffcdedb12af5b1f31bf6ee49fabb`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Contracts, allocation and valuation. Domain retains: Partner lifecycle.
- Acceptance: Conserve signed allocation across retirement and dissolution; preserve revisions.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_payables

- Manifest: `rust/crates/domains/payables/Cargo.toml`
- Git blob: `e34f498e044ff1001b0d53dbb9f93e35688b6b34`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Money and temporal primitives. Domain retains: Supplier obligations.
- Acceptance: Reconcile control totals; distinguish missing amounts from zero.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_payments

- Manifest: `rust/crates/domains/payments/Cargo.toml`
- Git blob: `a41e4cf404ad00c904ee6f2d0a00e496db70b525`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Money and occurrence semantics. Domain retains: Terminal observations.
- Acceptance: Reject conflicting duplicate observation identities; no custody or transfer implied.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## Boundary

No reverse dependency from Common to any consumer. No source imports or resolved Cargo graph verified. No tests executed or gates closed. Cumulative manifest coverage 35/63; 28 pending.
