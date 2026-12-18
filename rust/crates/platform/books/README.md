# README

**Contract:** TRUST5-085 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 284](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md#L284).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Start with BOOKS-DESIGN.md and docs index; route lifecycle and metadata to Books and authorizations/accounting to their owners.

## Boundary

Books owns Book lifecycle and metadata; financial and authorisation authority remains external.

## Failure

BooksIndexIncomplete if entry conflates authorities or selected docs are missing.

## Acceptance fixture TRUST5-085-A1

User attaching document reaches Books integration rather than a fictitious local document ingester.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.

## Navigation

- [Canonical pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md)
- [docs/BOOK_MODEL.md](docs/BOOK_MODEL.md)
- [docs/LIFECYCLE.md](docs/LIFECYCLE.md)
- [docs/OWNERSHIP.md](docs/OWNERSHIP.md)
- [docs/RECOVERY.md](docs/RECOVERY.md)
- [docs/READINESS.md](docs/READINESS.md)
- [docs/CONTAINER_ARCHITECTURE.md](docs/CONTAINER_ARCHITECTURE.md)
- [docs/LEDGER_INTEGRATION.md](docs/LEDGER_INTEGRATION.md)
- [docs/README.md](docs/README.md)
