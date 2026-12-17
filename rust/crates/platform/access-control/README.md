# README

**Contract:** TRUST5-076 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 328](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md#L328).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Route to master, responsibilities, decision composition and upstream identity/tenancy inputs; local facts do not authorize protected effects.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AccessIndexAuthorityConflict fails documentation review.

## Acceptance fixture TRUST5-076-A1

Role review reaches Security composition boundary instead of assuming role equals permit.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.

## Navigation

- [Canonical pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md)
- [docs/RESPONSIBILITY_BOUNDARIES.md](docs/RESPONSIBILITY_BOUNDARIES.md)
- [docs/DECISION_COMPOSITION.md](docs/DECISION_COMPOSITION.md)
- [docs/IDENTITY_INTEGRATION.md](docs/IDENTITY_INTEGRATION.md)
