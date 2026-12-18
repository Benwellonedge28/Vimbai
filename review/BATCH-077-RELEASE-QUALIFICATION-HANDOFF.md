# CI/CD release qualification and migration-safe rollback

Design-only, synthetic; all acceptance NotRun. No workflow dispatched, artifact pushed, cluster changed, database migrated or credentials accessed. [Contracts](BATCH-077-OPERATION-INDEX.md) · [Source trace](BATCH-077-SOURCE-TRACE.md) · [Reconciliation](BATCH-077-RECONCILIATION.md) · [Acceptance](BATCH-077-ACCEPTANCE-METHOD.md).

## What the pinned source shows

- Postgres integration fixtures return early when the configured test backend is unavailable. A green surrounding workflow is not proof that these assertions executed. CI also has selective conditions. Validate prescribed mandatory jobs actually run for the candidate profile, including a negative fixture where backend absence cannot pass the gate.
- Staging publishes a mutable staging label and guards deployment steps on configuration. Production builds/pushes reference tags including latest, and guards deployment using a configuration check; its shown verification lists pods, services and ingress. These are pinned source observations, not claims about active credentials, deployments, digest or readiness. List/health output alone cannot show correct artifact and transaction correctness.
- The rollback workflow accepts a prior version tag and uses image/rollout actions. Its code alone demonstrates neither current schema compatibility nor no loss of R2-committed data. Preserve known service names (including api-gateway), existing read/history behavior and use old workflow artifacts as evidence only within their exact bounds. This package proposes contracts, not executable workflow YAML or deploy commands.

## ABI and mandatory evidence

Define CandidateId, original source commit, workflow graph revision, dependency/config/toolchain input digests, per-component and platform artifact digest, execution attempt and fixture manifest. For OCI distinguish platform-specific manifest digest from an image-index digest and verify the requested platform mapping and runtime image ID. Bind qualified staged and observed target results to the exact promoted bytes; rebuild with same tag is a distinct input. Name stage receipts individually: artifact provenance, deterministic compatibility list, real backend execution, migration and mixed-version proof where required, independent protection/Scope authorization, isolated restore where applicable and exact target verification. A green UI label, registry push, or job receipt for one gate does not satisfy a different owner. Use statuses NotRun (including skipped), Blocked (required capability/evidence absent), Fail (observed mismatch), Pass (observed exact assertion), and reasoned policy-approved NotApplicable. Only qualifying Pass satisfies mandatory run requirements; exception policies cannot silently erase a mandatory gate.

Approval binds candidate digest, target, policy/gate summary, effective window and actor authority. Do not authorize from branch name or ambient role. No actual provider secrets in receipts; use redacted references and immutable provenance. Advisory verifies prepare steps, owner operation receipts verify effect. Commands carry an exact semantic identity and expected target/fence generation; watchers and retry use original scope and digest. Unknown is neither abort nor permission for a second promotion or rollback. Native Safe Rust model for new internal services and per-source Markdown companions. Serialize write generation and migration effects durably, independent of CI worker ordering.

## Synthetic decision matrix

| Scenario | Evidence | Required outcome |
|---|---|---|
| R1 baseline | Actual target D1, schema S1, authority cut W1 | Frozen observed baseline, not tag inference |
| R2 build D2 but Postgres skipped | Checker passed wrapper only | Required conformance NotRun; promotion blocked |
| D2 with qualified compatibility | Real synthetic backend assertions for D2, additive S2-expand, actual staged D2 and verified recovery where required | Eligible *proposal* only after approval; no deployment from document |
| Canary claims D2, observed D1 or missing target | Desired spec/ACK but no matching image proof | Discrepancy or Unknown; do not expand |
| R2 on S2-expand with verified old runtime | D1 can read/write actual R2-format values under current fences, no remaining incompatible jobs | Rollback eligible as separately authorized exact D1 binary change, no automatic schema downgrade |
| R2 reached S3-contract or incompatible committed writes | D1 compatibility absent or negative | Hold/qualify forward repair or isolated recovery; no blind D1 restart or live destructive restore |

A staged ticket comprises expected target scope, desired immutable artifacts, current platform and backing data compatibility. Canary confirms actual digest, readiness, policy-scoped critical probes using synthetic data, expected topology and effect-cut health, before a separate traffic expansion. No skipping required tests because missing runner capabilities. When a lease/revision becomes stale, freeze new effects and resolve prior outcome. Any unrelated environment or target receipt is insufficient.

## Recovery and implementation order

1. **Characterize** current workflow conditionals, capabilities, build outputs and runtime probes. Extract a stable candidate/gate index with exact receipts, current policy and private evidence access. Verify one skipped Postgres check and one source/digest mismatch are refused.
2. **Promote immutable candidates** in design: bind staged bytes and qualified target manifests to allowed reader. Add canary/writer cut checks, distinct publish vs adopt, and restart after unknown response. Verify stale tags do not qualify.
3. **Qualify database steps** with exact schema transitions, keep S2 additive through the defined compatibility window, verify mixed-version readers and writers sequestered from production, and separate S3 contraction with independent approval. Prove no data or record loss, exact units, and no unexpected owner effects under isolated replay.
4. **Gate recovery** by verified actual archive digest and isolated target restore, searchable owner outcome receipts, expected cut and replay coverage after it. Backup metadata is not restore evidence. Before activation distinguish verified recovery loss bounds from destructive live cutover; separate authority required. Do not discard committed write history for binary rollback.
5. **Operationalize decision reporting:** scope/authorize evidence viewers, retain historical attempts, publish checks with NotRun/Blocked/Fail/Pass by stage, and retain prior lookup when intake paused. Actual execution requires separate user direction and qualified environment prerequisites.
