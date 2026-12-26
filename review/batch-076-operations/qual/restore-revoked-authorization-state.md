# Restore revoked authorization state

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-076-SCOPED-BOOK-PORTABILITY-HANDOFF.md) · [Source trace](../../BATCH-076-SOURCE-TRACE.md).

**Scope and design owners:** [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md) · [EXPORT_RECORDS.md](../../../rust/crates/platform/integrations/docs/operations/EXPORT_RECORDS.md)

**Typed input / prestate:** ArchiveCut, CurrentGrantFence, Actor

**Decision / exact output:** Eligible result only under current policy

**Qualification and no-effect condition:** Older archive grant does not revive access

**Legacy compatibility:** Archived evidence remains protected

## Acceptance cases

### B076-qual-restore-revoked-authorization-state-01: control

Run authorized two-row fixture and inspect original and minimized exported bytes, metadata and owner outcomes.

### B076-qual-restore-revoked-authorization-state-02: scope

Swap Book, user, recipient, request purpose, grant epoch, linked resource or destination with matching visible names; safe denial or authorized omission.

### B076-qual-restore-revoked-authorization-state-03: weak-proof

Substitute login, membership, read permission, copied package, backup metadata or job completion for required export or import authority.

### B076-qual-restore-revoked-authorization-state-04: boundary

Exercise expiry equality, scope reduction, unsupported schema, omitted-resource signal or unknown evidence as applicable; never grant by fallback.

### B076-qual-restore-revoked-authorization-state-05: replay

Replay same operation/digest then change scope or canonical digest. No duplicate publication, leaked omitted data or accidental import.

### B076-qual-restore-revoked-authorization-state-06: interleaving

Race revocation, packing, availability and read-only open; prove current authority at exposure and preserve original immutable source.

### B076-qual-restore-revoked-authorization-state-07: interruption

Interrupt before and after possible artifact readiness; resolve original identity without manufacturing a new external release.

### B076-qual-restore-revoked-authorization-state-08: legacy

Keep explicit owner/Book identifiers and prior safe response shapes; old database dumps and exports do not bypass current policy.

### B076-qual-restore-revoked-authorization-state-09: owner-and-data-isolation

Verify no external fetch or disclosure, original/source writes, new Book enrollment, ownership transfer, or implied full backup.
