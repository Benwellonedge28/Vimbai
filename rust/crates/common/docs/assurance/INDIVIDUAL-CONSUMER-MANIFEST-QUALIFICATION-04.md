# Individual consumer manifest qualification 04 — Batch 196

Pinned commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Seven retrieved manifests; all declare Common and Store via relative paths, and workspace serde_json. No Common feature override. Initial tax path returned 404; taxation path succeeded.

## vimbai_service_payroll

- Manifest: `rust/crates/domains/payroll/Cargo.toml`
- Git blob: `825a52eb59b8ecead97f0d201f3a0b34540e467e`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Money and calendar. Domain retains: Benefits and leave.
- Acceptance: Reject invalid accrual intervals; preserve signed amounts.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_receivables

- Manifest: `rust/crates/domains/receivables/Cargo.toml`
- Git blob: `bdd58f84e11b911557513f0a3dc42f3fa741f998`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Money and valuation. Domain retains: Debt recovery.
- Acceptance: Distinguish missing amounts from zero; reconcile writeoffs and recoveries.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_reporting

- Manifest: `rust/crates/domains/reporting/Cargo.toml`
- Git blob: `06a40e6f78e4f203ab993e607e41dbbf53750a48`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Encoding and presentation. Domain retains: Report generation.
- Acceptance: Locale changes must not change authoritative totals.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_security

- Manifest: `rust/crates/domains/security/Cargo.toml`
- Git blob: `6347d63d6465079eeed9b58050aa4f8190a6b785`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Identifiers and digest primitives. Domain retains: Access decisions.
- Acceptance: Invalid evidence must not silently permit access.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_tax

- Manifest: `rust/crates/domains/taxation/Cargo.toml`
- Git blob: `0e180839dfc81d8f588e2050e0b24e1b05660d2a`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Jurisdiction and rounding. Domain retains: Tax policy and returns.
- Acceptance: Reproduce historical tax editions and explicit rounding.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_treasury

- Manifest: `rust/crates/domains/treasury/Cargo.toml`
- Git blob: `cc789ac8ba0dd325a457dbe4ada810720f35a7e7`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: vimbai_treasury_fx.
- Proposed provider: Currency and financial mathematics. Domain retains: Cash management.
- Acceptance: Reject missing rates and preserve conversion residuals.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## vimbai_service_workflow

- Manifest: `rust/crates/domains/workflow/Cargo.toml`
- Git blob: `ba127ab44ccd7cd54db99d7ceda3e06aff98a6a6`
- Normal dependencies: `vimbai_common` (`../../common`), `vimbai_store` (`../../adapters/database`), `serde_json`; additional internal dependency: none.
- Proposed provider: Identifiers and temporal validation. Domain retains: Workflow execution.
- Acceptance: Reject conflicting duplicate transition identities.
- Evidence required: inventory actual imports, resolve Cargo features, compare baseline and candidate outputs, run Rust regression tests and record commit, lockfile and log digests. Status: open.

## Boundary

No reverse dependency from Common to any consumer. No source imports or resolved Cargo graph verified. No tests executed or gates closed. Cumulative manifest coverage 42/63; 21 pending.
