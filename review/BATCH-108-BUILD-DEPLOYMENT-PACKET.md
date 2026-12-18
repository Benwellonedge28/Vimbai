# Batch 108: build and deployment implementation handoff

Pinned [Vimbai source](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d). Design-only. None of these workflows, scripts, containers, clusters, scans or restores ran. The [explicit fixture index](BATCH-108-EXPLICIT-FIXTURES.md) records expected outcomes, not test results.

## One identity chain for promotion

1. Identify a candidate by commit, build definition and dependency/material digests, component, platform and immutable artifact digest. Attach the rendered configuration digest, environment identity and schema-compatibility receipt when deciding promotion. Never compare mutable tags as proof that two stages used the same binary.
2. Classify each independently observed gate as NotRun, Blocked, Failed or Pass. Capture relevant candidate, scope, exact check and trusted run identity; optional skip is explicitly qualified by policy only and never reported as execution. Static success, candidacy, build, publication, workload rollout, live data-path execution and route activation are different events.
3. Stage or activate only the authorized expected workload set; report observed runtime image digest and readiness evidence, preserving worker/job-specific and selected-backend behavior. Discovering an unrelated Deployment in the namespace never silently expands authority. Verify current storage compatibility before routing. No criterion in this packet grants real deployment permission.
4. Link rollback to previously eligible immutable artifact and independently prove it can read new durable state. If any business writes would need to be lost, hold or roll forward. Restoration tests are isolated, compare exact bytes, selected backend and owner-level readback, and cannot substitute for actual publication or data restoration.
5. Offline delivery is cross-platform qualification, not copying a binary: qualify the declared architecture/OS, actually isolated execution, cold readback, shutdown and integrity. No bundle contains user state, credentials or default production authorization. Monitoring assertions similarly require independently observed data; collector start and healthy process are not coverage.

This packet preserves existing scripts, YAML, validation behavior and workflow triggers. Protected gates supplement rather than relabel these legacy outputs. The prior 1,750 exact source paths remain registered; this pass adds verification depth to selected companions, not new unique source paths.

## Reconciliation against infrastructure design baselines

The repository's design headers identify older verified cuts. Treat their D4 labels where present as targets, not verification of current workloads. This packet compares their stated scope with the selected current files rather than replacing those design masters.

- [Kubernetes design](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/KUBERNETES-DESIGN.md) assigns orchestration and recoverability to infrastructure; the file companions now require actual rendered and observed workload identity, selector reachability and compatible backend evidence independently.
- [Compose design](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/compose/COMPOSE-DESIGN.md) sets a single-host/offline-first scope; the variant contracts explicitly distinguish local file store, database-enabled tests and observability instead of promoting one result across variants.
- [Docker design](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/docker/DOCKER-DESIGN.md) owns build/execution packaging; the per-image requirements add material provenance and independently tested runtime behavior without shifting service authority to an image.
- [Monitoring design](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/monitoring/MONITORING-DESIGN.md) distinguishes operations assurance; the config contracts distinguish expected targets and verified observed signals from mere collector startup.
- [Operator scripts design](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/scripts/SCRIPTS-DESIGN.md) covers operational automation and offline distribution. Preserve the legacy tooling while adding exact target qualification and isolated restore/offline execution gates before advancing readiness.
