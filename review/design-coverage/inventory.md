# Repository inventory contract — Batch 355

Status: proposed, unclaimed local draft. Authority: docs/design/DESIGN.md.

## Evidence and scope
Pinned commit: 0801fdb6807c99f985a6a8ace878cf9de42345c6. All 21 pages returned 2,025 entries in three retrieval groups. Aggregate counts are recorded in inventory-summary.json; individual paths and blob identities still require durable capture. Do not equate inventory with source review or implementation readiness.

## Inventory ownership and interface
The inventory owns immutable path, object kind, mode, object digest, size and commit identity; it does not own design status or source semantics. A future collector shall stream paginated entries into a commit-scoped staging store, verify page completeness, reject duplicate paths and conflicting object identities, and publish atomically only after reconciliation against the reported total. Preserve raw path identity without case folding; reject unsafe materialization paths. Symlinks and executable files are metadata-only until an authorized read mechanism exists. Never execute repository content during discovery.

## Coverage and recovery
Join each inventory record to exactly one primary design record, with additional references allowed. Distinguish observed, reviewed, drafted, integrated, verified and frozen. Missing or inaccessible content remains explicit. Resume by commit and page checkpoint; a changed commit requires a new inventory. Use configurable page and storage budgets, not fixed business ceilings. Restrict inventory access to authorized repository readers; sanitize diagnostic paths when exported. No accounting mutation or external transfer is permitted.

## Acceptance criteria (not executed)
1. Missing or repeated pages prevent publication.
2. Conflicting duplicate path identities fail closed.
3. Executable and binary entries remain visible even when content cannot be read.
4. Interrupted retrieval resumes without losing previously validated records.
5. Commit changes cannot mix snapshots.
6. A path mention cannot promote a design to verified status.
7. Resource exhaustion leaves the previous published snapshot intact.
8. Unauthorized inventory access is denied and audited.

Freeze requires retained per-path evidence, instruction resolution, consumer integration and passing tests.


## Batch 386 pinned Git inventory

See [repository-path-inventory.json](repository-path-inventory.json) for every tracked directory and blob at the reported main commit. Path discovery is complete for that Git tree. Per-path dependencies, ownership and source work remain separately classified. Historical summaries are retained.
