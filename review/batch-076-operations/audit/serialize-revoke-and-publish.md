# Serialize revoke and publish

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-076-SCOPED-BOOK-PORTABILITY-HANDOFF.md) · [Source trace](../../BATCH-076-SOURCE-TRACE.md).

**Scope and design owners:** [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [SECURITY-DESIGN.md](../../../rust/crates/domains/security/SECURITY-DESIGN.md)

**Typed input / prestate:** ExpectedGrantEpoch ReleaseOp RevokeOp

**Decision / exact output:** One qualified commit prevents later exposure if revoke wins

**Qualification and no-effect condition:** Stale publisher must revalidate before handoff

**Legacy compatibility:** Retain ordering evidence

## Acceptance cases

### B076-audit-serialize-revoke-and-publish-01: control

Run authorized two-row fixture and inspect original and minimized exported bytes, metadata and owner outcomes.

### B076-audit-serialize-revoke-and-publish-02: scope

Swap Book, user, recipient, request purpose, grant epoch, linked resource or destination with matching visible names; safe denial or authorized omission.

### B076-audit-serialize-revoke-and-publish-03: weak-proof

Substitute login, membership, read permission, copied package, backup metadata or job completion for required export or import authority.

### B076-audit-serialize-revoke-and-publish-04: boundary

Exercise expiry equality, scope reduction, unsupported schema, omitted-resource signal or unknown evidence as applicable; never grant by fallback.

### B076-audit-serialize-revoke-and-publish-05: replay

Replay same operation/digest then change scope or canonical digest. No duplicate publication, leaked omitted data or accidental import.

### B076-audit-serialize-revoke-and-publish-06: interleaving

Race revocation, packing, availability and read-only open; prove current authority at exposure and preserve original immutable source.

### B076-audit-serialize-revoke-and-publish-07: interruption

Interrupt before and after possible artifact readiness; resolve original identity without manufacturing a new external release.

### B076-audit-serialize-revoke-and-publish-08: legacy

Keep explicit owner/Book identifiers and prior safe response shapes; old database dumps and exports do not bypass current policy.

### B076-audit-serialize-revoke-and-publish-09: owner-and-data-isolation

Verify no external fetch or disclosure, original/source writes, new Book enrollment, ownership transfer, or implied full backup.
