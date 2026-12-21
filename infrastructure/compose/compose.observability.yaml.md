# File companion: compose.observability.yaml

**Exact source:** [infrastructure/compose/compose.observability.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/compose/compose.observability.yaml)

**Git blob:** `7a492bfe005ced8100cd4f2bf33bfaa980f17ac8` · 1509 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Require observed telemetry from the exact candidate

[Review scope](../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `7a492bfe005ced8100cd4f2bf33bfaa980f17ac8`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Monitoring pipeline owner

**Typed input and preconditions:** Pinned overlay adds collector, Prometheus and Grafana, explicitly does not enable exporter wiring..

**Required result:** Verify exact mounted config digest, target freshness and separately scoped signal provenance. Distinguish collector running from traces present.

**Failure/no-effect boundary:** Default local dashboard behavior is not a production release configuration; no instrumentation claims from running collector.

**Acceptance cases (NotRun):**

- B108-07-A: Metrics qualify only from allowed live targets and observed synthetic probe.
- B108-07-B: Collector up with no trace export returns NotObserved for traces.


## Implementation upgrade

Declaring Collector, Prometheus and Grafana makes services available for configuration, not reachable or ready.

## Proposed acceptance (NotRun)

Render base plus observability with inert images; verify expected telemetry targets and mounts without contacting any target or reporting service health.
