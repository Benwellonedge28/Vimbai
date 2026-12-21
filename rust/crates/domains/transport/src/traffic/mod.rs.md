# Ownership

This file owns owner-local facade for anonymous historical public aggregate traffic, congestion and duration descriptors, generic catalogue availability, provider-reference and as-of metadata. Exact planned Rust target `rust/crates/domains/transport/src/traffic/mod.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1790 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1790)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own live traffic monitoring, querying providers, route selection, navigation, dispatch, tracking people or vehicles. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Separate declared catalogue availability, reported aggregate measure, observed-versus-estimated duration kind, opaque source document and historical cut. None establishes current traffic, actual movement or individual arrival; no precise location or person data admitted.

Exact direct owner-local child contracts: [`traffic_observation.rs.md`](traffic_observation.rs.md), [`congestion_observation.rs.md`](congestion_observation.rs.md), [`route_availability.rs.md`](route_availability.rs.md), [`travel_time_observation.rs.md`](travel_time_observation.rs.md), [`provider_binding.rs.md`](provider_binding.rs.md), [`observation_freshness.rs.md`](observation_freshness.rs.md).

# Integration

```text
anonymous historical public aggregate documents and generic catalogue references
   ↓
historical traffic metadata facade
   ↓
public document catalogue reviewer
```

# Scalability

No semantic limit is imposed on aggregate report editions and catalogue description references. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ReportRef, CatalogueRef, DescriptorRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingSourceRef`, `CoverageIncomplete`, `RecordKindUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `TrafficReadRef`, `AggregateReportRef`, `DurationKind`, `SourceDocumentRef`, `HistoricalCutRef`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic aggregate report A carries a 10-minute estimate and no source cut, generic catalogue C labels descriptor published in historical edition. Facade reports both with explicit unknown coverage, no operational route, actual arrival or real-time information. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T126-H](../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h); the reference explains the owner boundary but does not certify implementation.
