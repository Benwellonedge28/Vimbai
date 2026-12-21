# Ownership

This file owns historical public civilian service catalogue availability-description record by opaque catalogue reference. Exact planned Rust target `rust/crates/domains/transport/src/traffic/route_availability.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1793 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1793)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own choosing routes, calculating route accessibility, live travel advice, operating transport or dispatch. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Historical declared catalogue availability is a document attribute scoped to edition; absent description is unknown and changed edition cannot imply real-world availability. No live routes, addresses, coordinates or personal journey inputs.

# Integration

```text
supplied historical public generic catalogue description
   ↓
availability descriptor reader
   ↓
public document catalogue
```

# Scalability

No semantic limit is imposed on generic catalogue description editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `PublicCatalogueRef, DescriptorRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `DescriptionMissing`, `EditionConflict`, `CoverageUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `PublicCatalogueRef`, `AvailabilityDescriptorRef`, `SourceEdition`, `DeclaredStatus`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic public catalogue edition A declares descriptor X published, edition B lacks descriptor. Reader reports historical A declaration and B unknown; cannot select route, infer availability now or travel. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T126-H](../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h); the reference explains the owner boundary but does not certify implementation.
