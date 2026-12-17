# Keep offline viewing isolated

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-076-SCOPED-BOOK-PORTABILITY-HANDOFF.md) · [Source trace](../../BATCH-076-SOURCE-TRACE.md).

**Scope and design owners:** [DATA_PORTABILITY.md](../../../rust/crates/adapters/database/docs/DATA_PORTABILITY.md) · [DATABASE-PORTABILITY.md](../../../rust/crates/adapters/database/specifications/DATABASE-PORTABILITY.md) · [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md)

**Typed input / prestate:** Local checked package, read-only entitlement, user choice

**Decision / exact output:** Two authorized rows without sync activity

**Qualification and no-effect condition:** No background upload, subscriptions or write jobs

**Legacy compatibility:** Source remains unchanged

## Acceptance cases

### B076-pack-keep-offline-viewing-isolated-01: control

Run authorized two-row fixture and inspect original and minimized exported bytes, metadata and owner outcomes.

### B076-pack-keep-offline-viewing-isolated-02: scope

Swap Book, user, recipient, request purpose, grant epoch, linked resource or destination with matching visible names; safe denial or authorized omission.

### B076-pack-keep-offline-viewing-isolated-03: weak-proof

Substitute login, membership, read permission, copied package, backup metadata or job completion for required export or import authority.

### B076-pack-keep-offline-viewing-isolated-04: boundary

Exercise expiry equality, scope reduction, unsupported schema, omitted-resource signal or unknown evidence as applicable; never grant by fallback.

### B076-pack-keep-offline-viewing-isolated-05: replay

Replay same operation/digest then change scope or canonical digest. No duplicate publication, leaked omitted data or accidental import.

### B076-pack-keep-offline-viewing-isolated-06: interleaving

Race revocation, packing, availability and read-only open; prove current authority at exposure and preserve original immutable source.

### B076-pack-keep-offline-viewing-isolated-07: interruption

Interrupt before and after possible artifact readiness; resolve original identity without manufacturing a new external release.

### B076-pack-keep-offline-viewing-isolated-08: legacy

Keep explicit owner/Book identifiers and prior safe response shapes; old database dumps and exports do not bypass current policy.

### B076-pack-keep-offline-viewing-isolated-09: owner-and-data-isolation

Verify no external fetch or disclosure, original/source writes, new Book enrollment, ownership transfer, or implied full backup.
