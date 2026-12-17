# README

**Contract:** TRUST5-087 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 272](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L272).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Start at the canonical Documents design then docs index; route source bytes, immutable revision and rendering to Documents.

## Boundary

Documents owns immutable document versions, render and issuance, not postings or tenancy.

## Failure

DocumentsIndexUnqualified if index treats financial publication as Document authority.

## Acceptance fixture TRUST5-087-A1

Importer reaches schema and migration guidance from root.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.

## Navigation

- [Canonical pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md)
- [docs/DOCUMENT_MODEL.md](docs/DOCUMENT_MODEL.md)
- [docs/SCHEMA_SPECIFICATION.md](docs/SCHEMA_SPECIFICATION.md)
- [docs/ACCESSIBILITY.md](docs/ACCESSIBILITY.md)
- [docs/READINESS.md](docs/READINESS.md)
- [docs/SECURITY_MODEL.md](docs/SECURITY_MODEL.md)
- [docs/MIGRATION.md](docs/MIGRATION.md)
- [docs/README.md](docs/README.md)
