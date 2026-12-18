# Select two authorized records

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-076-SCOPED-BOOK-PORTABILITY-HANDOFF.md) · [Source trace](../../BATCH-076-SOURCE-TRACE.md).

**Scope and design owners:** [DATA_PORTABILITY.md](../../../rust/crates/adapters/database/docs/DATA_PORTABILITY.md) · [DATABASE-PORTABILITY.md](../../../rust/crates/adapters/database/specifications/DATABASE-PORTABILITY.md) · [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md)

**Typed input / prestate:** B1, selection R1 and R2, content cut C1

**Decision / exact output:** Exactly two candidate records

**Qualification and no-effect condition:** No default whole-book expansion

**Legacy compatibility:** Keep original record identities in protected source

## Acceptance cases

### B076-pack-select-two-authorized-records-01: control

Run authorized two-row fixture and inspect original and minimized exported bytes, metadata and owner outcomes.

### B076-pack-select-two-authorized-records-02: scope

Swap Book, user, recipient, request purpose, grant epoch, linked resource or destination with matching visible names; safe denial or authorized omission.

### B076-pack-select-two-authorized-records-03: weak-proof

Substitute login, membership, read permission, copied package, backup metadata or job completion for required export or import authority.

### B076-pack-select-two-authorized-records-04: boundary

Exercise expiry equality, scope reduction, unsupported schema, omitted-resource signal or unknown evidence as applicable; never grant by fallback.

### B076-pack-select-two-authorized-records-05: replay

Replay same operation/digest then change scope or canonical digest. No duplicate publication, leaked omitted data or accidental import.

### B076-pack-select-two-authorized-records-06: interleaving

Race revocation, packing, availability and read-only open; prove current authority at exposure and preserve original immutable source.

### B076-pack-select-two-authorized-records-07: interruption

Interrupt before and after possible artifact readiness; resolve original identity without manufacturing a new external release.

### B076-pack-select-two-authorized-records-08: legacy

Keep explicit owner/Book identifiers and prior safe response shapes; old database dumps and exports do not bypass current policy.

### B076-pack-select-two-authorized-records-09: owner-and-data-isolation

Verify no external fetch or disclosure, original/source writes, new Book enrollment, ownership transfer, or implied full backup.
