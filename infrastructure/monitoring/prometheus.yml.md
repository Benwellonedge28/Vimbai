# File companion: prometheus.yml

**Exact source:** [infrastructure/monitoring/prometheus.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/monitoring/prometheus.yml)

**Git blob:** `e245ecd8ca4473d4593d72f35f5fc27405b330c3` · 3507 bytes · mode `100644`

**Profile and scope:** Monitoring. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Verify monitor targets against current overlay

[Review scope](../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e245ecd8ca4473d4593d72f35f5fc27405b330c3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Monitoring owner

**Typed input and preconditions:** Pinned file includes static component host targets and production-labeled external metadata..

**Required result:** Bind environment labels and actual expected workload target inventory; preserve legacy dashboards separately while introducing freshness and absence evidence.

**Failure/no-effect boundary:** Static YAML and collector health do not prove samples exist; no data never means measured zero.

**Acceptance cases (NotRun):**

- B108-13-A: Rendered target not deployed yields MissingTarget independently of parser result.
- B108-13-B: Observed fresh sample with approved labels qualifies that target only.


## Implementation upgrade

Declared scrape jobs describe intended coverage, not measured healthy targets or a zero metrics value.

## Proposed acceptance (NotRun)

Parse expected vimbai-api-gateway job once and supply missing sample input; coverage remains unverified without a network scrape.
