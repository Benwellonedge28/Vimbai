# Batch 192 — Workspace lockfile and consumer baseline

Pinned commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`.
Fresh retrieval: `rust/Cargo.toml` blob `b509c6f4df352a5d178b678eb7affce1419792e9`; `rust/Cargo.lock` blob `f18240a9173546168c3a8c7bb6f2222e8e315d55`. Full returned lockfile text contained 452 package sections. Static inspection only, not Cargo execution.

Workspace resolver 2, edition 2021, release LTO and codegen-units 1. Native is explicitly a separate workspace according to the manifest comment. Common remains a single workspace member. No new package admission.

| Package | Locked version | Qualification |
|---|---|---|
| serde | 1.0.229 | direct; workspace derive |
| serde_json | 1.0.151 | direct; workspace preserve_order |
| bigdecimal | 0.4.11 | direct; workspace serde |
| num-bigint | 0.4.8 | transitive via bigdecimal |
| num-integer | 0.1.47 | transitive via bigdecimal |
| num-traits | 0.2.19 | transitive via bigdecimal |
| indexmap | 2.7.1 | transitive via serde_json |

Preserve Money identity. Transitive packages are not permission for direct imports. Any direct dependency addition requires ownership, license, target, feature, offline availability, resource and security qualification. preserve_order is not canonical ordering or exact numeric lexeme preservation. No feature changes admitted.

## Lockfile reverse references

Each row is a package record listing vimbai_common directly, not proof of a source import, active target, or workspace membership. Inspect each consumer manifest and actual imports before migration. Preserve legacy APIs until consumer-specific evidence is accepted.

| Package | Required next evidence | Status |
|---|---|---|
| `vimbai-ledger-core` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_advisory` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_alerts` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_api` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_assets` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_assurance` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_automation` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_automation_hands` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_bridge` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_budgeting` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_cache` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_capital_valuation` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_cost_accounting` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_documents` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_equity_payroll` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_financial_integrity` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_group_accounting` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_ifrs` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_ledger_services` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_market_risk` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_notifications` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_performance_measures` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_ratios_statements` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_reporting` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_scale` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_accounting` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_admin` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_analytics` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_audit` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_banking` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_budgeting` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_compliance` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_costing` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_data` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_equity` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_events` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_finance` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_identity` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_integrations` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_invoicing` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_multimodal` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_npo` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_offline_sync` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_partnerships` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_payables` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_payments` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_payroll` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_receivables` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_reporting` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_security` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_tax` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_treasury` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_service_workflow` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_sso` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_store` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_sync` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_tax` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_tax_reporting` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_tenancy` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_treasury_fx` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_variance` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_webhooks` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |
| `vimbai_worker` | Manifest path, dependency kind/features/target, imports, compile and regression evidence | Open |

## Execution gates (not executed)

From rust/ at the pinned checkout, record toolchain and lockfile digest; run `cargo metadata --locked --format-version 1`, `cargo tree --locked -p vimbai_common -e features`, `cargo tree --locked -i vimbai_common`, `cargo test --locked -p vimbai_common -- --list`, then `cargo test --locked -p vimbai_common`. Repeat qualified target/feature combinations and consumer builds; use offline mode where dependencies are available. Do not silently regenerate lockfile. Record failures and unavailable toolchains. Check native workspace separately if in scope. Compare resolved package edges separately from module, semantic, verification and runtime graphs; 573/135 design edges are not Cargo edges. No G1–G7 closure.


## Batch 193 — consumer manifest qualification

19 of 63 lockfile consumer records matched to retrieved manifests; 44 remain. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-01.md` for pinned blobs, proposed migration reviews and acceptance evidence. Source imports, Cargo resolution and Rust execution remain pending. No admission.


## Batch 194 - business consumer manifests

Eight additional pinned manifests inspected; cumulative 27/63, 36 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-02.md` for individual evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 195 - business consumer manifests

Eight additional pinned manifests inspected; cumulative 35/63, 28 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-03.md` for blob evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 196 - business consumer manifests

Seven additional pinned manifests inspected; cumulative 42/63, 21 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-04.md` for blob evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 197 — Platform consumer manifests

Seven additional pinned manifests inspected and matched to lockfile identities; cumulative 49/63, 14 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-05.md` for individual blob evidence, ownership and acceptance specifications. No source import qualification, Cargo execution, migration or gate closure.


## Batch 198 — additional consumer qualification

Seven manifests matched to lockfile package identities; cumulative 56/63. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-06.md`. Documents and Automation Hands paths corrected using workspace evidence; Common alias `common` must be included in import inventory. Source and runtime qualification remain open.


## Batch 199 — final consumer manifests

Seven remaining consumer manifests inspected at pinned commit; see `common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-07.md`. Financial Integrity uses a development dependency; API, Sync and Worker use alias `common`. Source imports, Cargo resolution and migration remain open. No gate closure.


## Batch 200 - Collective consumer identity reconciliation

All 63 archived manifest records match the lockfile identity register exactly once after heading normalization. Three fresh crate roots inspected; no explicit Common token matches in those roots. Source-level qualification remains open. See assurance/COLLECTIVE-CONSUMER-IDENTITY-SOURCE-INVENTORY.md. No gate closed.
