# README

**Contract:** TRUST5-004 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 286](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L286).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Route evidence, custody, independent review and verification; distinguish scoped audit assertions from accounting source truth.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

AuditIndexAuthorityConflict on checksum-as-assurance wording.

## Acceptance fixture TRUST5-004-A1

Evidence reviewer reaches verification without write access to source ledger.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.

## Navigation

- [Canonical pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md)
- [docs/INDEPENDENCE.md](docs/INDEPENDENCE.md)
- [docs/CHAIN-OF-CUSTODY.md](docs/CHAIN-OF-CUSTODY.md)
- [docs/VERIFICATION.md](docs/VERIFICATION.md)
