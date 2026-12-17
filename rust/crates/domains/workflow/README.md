# README

**Contract:** TRUST5-071 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 365](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L365).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Route definitions and token lifecycle to Workflow, durable handoff to coordination design and actual effects to named domains.

## Boundary

Workflow owns process state; Runtime coordinates work and effect owners confirm actual outcomes.

## Failure

WorkflowIndexMissingHandoff cannot qualify execution navigation.

## Acceptance fixture TRUST5-071-A1

Reader investigating lost ACK finds durable coordination and runtime integration.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.

## Navigation

- [Canonical pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md)
- [docs/architecture/overview.md](docs/architecture/overview.md)
- [docs/architecture/durable-coordination.md](docs/architecture/durable-coordination.md)
- [docs/architecture/runtime-integration.md](docs/architecture/runtime-integration.md)
