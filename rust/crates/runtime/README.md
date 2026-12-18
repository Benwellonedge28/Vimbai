# README

**Contract:** TRUST5-122 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 301](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/runtime/RUNTIME-DESIGN.md#L301).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Route execution, concurrency, dependency boundaries and resilience to architecture; scheduling is not owner effect authority.

## Boundary

Runtime supplies scheduling and coordination, not business decisions or effect receipts.

## Failure

RuntimeIndexUnqualified if dispatch acknowledgment is labelled business success.

## Acceptance fixture TRUST5-122-A1

Cancellation reviewer reaches execution and recovery with original outcome handling.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.

## Navigation

- [Canonical pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/runtime/RUNTIME-DESIGN.md)
- [docs/architecture/overview.md](docs/architecture/overview.md)
- [docs/architecture/execution-model.md](docs/architecture/execution-model.md)
- [docs/architecture/resilience-model.md](docs/architecture/resilience-model.md)
