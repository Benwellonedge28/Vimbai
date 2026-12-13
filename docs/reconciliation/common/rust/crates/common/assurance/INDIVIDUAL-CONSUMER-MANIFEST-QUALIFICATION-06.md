# Batch 198 — Individual consumer manifest qualification 06

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Seven manifests freshly retrieved. Initial documents and automation-hands paths returned 404; workspace manifest established corrected paths. All seven declare Common and Store; automation-hands uses dependency aliases. No Common-specific features declared.

## vimbai_alerts

- Path: `rust/crates/platform/alerts/Cargo.toml`
- Git blob: `7f32dba6c7705027faca578cf6053fdd3688dbe6`
- Common path: `../../common`; Store path: `../../adapters/database`.
- Other declarations: serde_json workspace.
- Proposed ownership: Qualified comparisons and time; alert rules remain platform-owned.
- Proposed acceptance: Missing threshold evidence must not trigger a fabricated alert.
- Open evidence: source imports (including aliases), resolved features, baseline and candidate Rust builds, regression results and independent review.

## vimbai_webhooks

- Path: `rust/crates/platform/webhooks/Cargo.toml`
- Git blob: `60570b518460db7e7e9f2533cf49f0c5409e9dc3`
- Common path: `../../common`; Store path: `../../adapters/database`.
- Other declarations: hmac 0.12; sha2 0.10; serde derive; serde_json 1.
- Proposed ownership: Canonical bytes and digest primitives; signing keys, delivery and retry remain Webhooks-owned.
- Proposed acceptance: Verify signatures against exact historical bytes; reject altered payloads.
- Open evidence: source imports (including aliases), resolved features, baseline and candidate Rust builds, regression results and independent review.

## vimbai_service_admin

- Path: `rust/crates/platform/admin/Cargo.toml`
- Git blob: `086597a5ce9bfe32eebd206c943c5f3d429a8f36`
- Common path: `../../common`; Store path: `../../adapters/database`.
- Other declarations: serde_json workspace; MIT package license.
- Proposed ownership: Identifiers and temporal primitives; rollout decisions remain Admin-owned.
- Proposed acceptance: Reject ambiguous rollout intervals; review license separately.
- Open evidence: source imports (including aliases), resolved features, baseline and candidate Rust builds, regression results and independent review.

## vimbai_service_identity

- Path: `rust/crates/domains/identity/Cargo.toml`
- Git blob: `015d031029948bb1388e46464177f203f459db11`
- Common path: `../../common`; Store path: `../../adapters/database`.
- Other declarations: serde_json workspace.
- Proposed ownership: Financial identity records and checks remain domain-owned; SSO remains separate.
- Proposed acceptance: Reject conflicting identity namespaces; never infer authentication from financial identity.
- Open evidence: source imports (including aliases), resolved features, baseline and candidate Rust builds, regression results and independent review.

## vimbai_service_multimodal

- Path: `rust/crates/domains/multimodal/Cargo.toml`
- Git blob: `c9dc8bfe494879da34e6b01d8b0e5ac984fdc5c2`
- Common path: `../../common`; Store path: `../../adapters/database`.
- Other declarations: serde derive; serde_json 1; MIT package license.
- Proposed ownership: Exact parsing and units; extraction and corrections remain Multimodal-owned.
- Proposed acceptance: Preserve original evidence; invalid OCR amount must not become zero.
- Open evidence: source imports (including aliases), resolved features, baseline and candidate Rust builds, regression results and independent review.

## vimbai_documents

- Path: `rust/crates/platform/documents/Cargo.toml`
- Git blob: `2026914f585952b5d21971826ab32d470e595e9d`
- Common path: `../../common`; Store path: `../../adapters/database`.
- Other declarations: serde_json workspace.
- Proposed ownership: Digest and canonical encoding; document content, links and storage remain Documents-owned.
- Proposed acceptance: Changed bytes invalidate checksum evidence; preserve original document bytes.
- Open evidence: source imports (including aliases), resolved features, baseline and candidate Rust builds, regression results and independent review.

## vimbai_automation_hands

- Path: `rust/crates/application/automation-hands/Cargo.toml`
- Git blob: `b840b6d29c4011e4d511ba90042ab74a3636f85e`
- Common path: `../../common`; Store path: `../../adapters/database`.
- Other declarations: serde_json workspace; aliases automation, accounting, assets, common, store.
- Proposed ownership: Common supplies pure primitives; action execution and refusal remain application-owned.
- Proposed acceptance: Reject invalid action inputs before mutation; preserve downstream authorization and idempotency.
- Open evidence: source imports (including aliases), resolved features, baseline and candidate Rust builds, regression results and independent review.

56/63 manifest records inspected cumulatively; seven remain. No migration, dependency admission or gate closure.
