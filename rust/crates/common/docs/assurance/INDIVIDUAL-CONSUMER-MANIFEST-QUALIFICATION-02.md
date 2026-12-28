# Batch 194 — Individual consumer manifest qualification 02

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Eight manifests freshly retrieved. All declare Common at ../../common and Store at ../../adapters/database in ordinary dependencies. No Common-specific feature override observed. Source imports and resolved features remain open.

## vimbai_assets

- Manifest: `rust/crates/domains/assets/Cargo.toml`
- Git blob: `a19602ffe76116ffa3b3f8c83d06b55c0dfae1ad`
- Other declared dependencies: serde, serde_json.
- Manifest responsibility: Depreciation, impairment, inventory valuation.
- Proposed migration and acceptance: Qualify Money, calendar and valuation; preserve asset lifecycle and policy. Test signed residual and historical replay.
- Required evidence: source import inventory, baseline and candidate locked Rust builds, historical fixtures, output comparison and independent review. No cutover or admission.

## vimbai_automation

- Manifest: `rust/crates/domains/automation/Cargo.toml`
- Git blob: `39e5c1a6870004e6877486161a382d8753fe19f3`
- Other declared dependencies: indexmap 2.7.1, serde derive, serde_json.
- Manifest responsibility: Scheduler state machine.
- Proposed migration and acceptance: Qualify identifiers and temporal primitives; preserve task execution. Test ambiguous time and deterministic ordering.
- Required evidence: source import inventory, baseline and candidate locked Rust builds, historical fixtures, output comparison and independent review. No cutover or admission.

## vimbai_service_analytics

- Manifest: `rust/crates/domains/analytics/Cargo.toml`
- Git blob: `7c70b7b24ef1270d9e2b5140fdd7217c2e74ff2f`
- Other declared dependencies: serde_json.
- Manifest responsibility: Industry benchmarks.
- Proposed migration and acceptance: Qualify statistics and uncertainty; preserve peer selection. Test empty samples and undefined ratios.
- Required evidence: source import inventory, baseline and candidate locked Rust builds, historical fixtures, output comparison and independent review. No cutover or admission.

## vimbai_service_audit

- Manifest: `rust/crates/domains/audit/Cargo.toml`
- Git blob: `ffe26145399d0197d53a3752071dacb1358ea927`
- Other declared dependencies: serde_json.
- Manifest responsibility: Engagements, findings, sampling.
- Proposed migration and acceptance: Qualify hashing and statistical primitives; preserve audit conclusions. Test evidence digest and reproducible supplied randomness.
- Required evidence: source import inventory, baseline and candidate locked Rust builds, historical fixtures, output comparison and independent review. No cutover or admission.

## vimbai_service_banking

- Manifest: `rust/crates/domains/banking/Cargo.toml`
- Git blob: `80b62d7b5810f56250c17eddc4adfa89de032817`
- Other declared dependencies: serde_json, vimbai_ledger_services.
- Manifest responsibility: Bank statements and reconciliation.
- Proposed migration and acceptance: Qualify exact Money, currency and dates; preserve reconciliation and ledger authority. Test malformed amounts and historical statement replay.
- Required evidence: source import inventory, baseline and candidate locked Rust builds, historical fixtures, output comparison and independent review. No cutover or admission.

## vimbai_service_budgeting

- Manifest: `rust/crates/domains/budgeting/Cargo.toml`
- Git blob: `f08447d0fc6b187864a8e52905480187bc3dd24d`
- Other declared dependencies: serde, serde_json.
- Manifest responsibility: Appropriation control.
- Proposed migration and acceptance: Qualify exact arithmetic and allocation; preserve commitments and expenditure control. Test signed conservation.
- Required evidence: source import inventory, baseline and candidate locked Rust builds, historical fixtures, output comparison and independent review. No cutover or admission.

## vimbai_service_compliance

- Manifest: `rust/crates/domains/compliance/Cargo.toml`
- Git blob: `69824190f8f5b356cd89c63f61327e3f35053274`
- Other declared dependencies: serde_json.
- Manifest responsibility: SOX controls and risks.
- Proposed migration and acceptance: Qualify standards and jurisdiction editions; preserve assessment. Test missing and conflicting editions.
- Required evidence: source import inventory, baseline and candidate locked Rust builds, historical fixtures, output comparison and independent review. No cutover or admission.

## vimbai_service_costing

- Manifest: `rust/crates/domains/costing/Cargo.toml`
- Git blob: `cca0a84bb4cfc6b047f6d45813a47f7e88d55f9d`
- Other declared dependencies: serde_json, vimbai_cost_accounting.
- Manifest responsibility: Costing and apportionment.
- Proposed migration and acceptance: Qualify allocation and numerical methods via calculation consumer; preserve cost attribution. Test signed residual and deterministic ties.
- Required evidence: source import inventory, baseline and candidate locked Rust builds, historical fixtures, output comparison and independent review. No cutover or admission.

## Collective disposition

27/63 manifest records inspected cumulatively; 36 remain. Banking and Costing introduce downstream relationships, not reverse Common dependencies. Automation indexmap declaration is not an exact pin. Preserve all existing APIs until source and runtime qualification. Initial larger retrieval attempt exceeded tool-call limit; successful retry covered these eight only. No Cargo execution or source changes.
