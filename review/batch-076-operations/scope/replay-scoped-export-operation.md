# Replay scoped export operation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-076-SCOPED-BOOK-PORTABILITY-HANDOFF.md) · [Source trace](../../BATCH-076-SOURCE-TRACE.md).

**Scope and design owners:** [PORTABILITY.md](../../../rust/crates/platform/books/docs/PORTABILITY.md) · [export_requirements.rs.md](../../../rust/crates/domains/security/src/book_security/export_requirements.rs.md) · [export_policy.rs.md](../../../rust/crates/domains/security/src/data_protection/export_policy.rs.md)

**Typed input / prestate:** OriginalOpId, Digest, CurrentReadGrant

**Decision / exact output:** Known result or Unknown

**Qualification and no-effect condition:** Changed scope conflicts; no duplicate publish

**Legacy compatibility:** Keep prior correlation

## Acceptance cases

### B076-scope-replay-scoped-export-operation-01: control

Run authorized two-row fixture and inspect original and minimized exported bytes, metadata and owner outcomes.

### B076-scope-replay-scoped-export-operation-02: scope

Swap Book, user, recipient, request purpose, grant epoch, linked resource or destination with matching visible names; safe denial or authorized omission.

### B076-scope-replay-scoped-export-operation-03: weak-proof

Substitute login, membership, read permission, copied package, backup metadata or job completion for required export or import authority.

### B076-scope-replay-scoped-export-operation-04: boundary

Exercise expiry equality, scope reduction, unsupported schema, omitted-resource signal or unknown evidence as applicable; never grant by fallback.

### B076-scope-replay-scoped-export-operation-05: replay

Replay same operation/digest then change scope or canonical digest. No duplicate publication, leaked omitted data or accidental import.

### B076-scope-replay-scoped-export-operation-06: interleaving

Race revocation, packing, availability and read-only open; prove current authority at exposure and preserve original immutable source.

### B076-scope-replay-scoped-export-operation-07: interruption

Interrupt before and after possible artifact readiness; resolve original identity without manufacturing a new external release.

### B076-scope-replay-scoped-export-operation-08: legacy

Keep explicit owner/Book identifiers and prior safe response shapes; old database dumps and exports do not bypass current policy.

### B076-scope-replay-scoped-export-operation-09: owner-and-data-isolation

Verify no external fetch or disclosure, original/source writes, new Book enrollment, ownership transfer, or implied full backup.
