# Ownership

This file owns owner-local facade for anonymous aggregate toll usage, opaque place-document references, independently supplied charge and receipt notes, exemption-document references and documentary reconciliation. Exact planned Rust target `rust/crates/domains/transport/src/tolls/mod.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1953 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1953)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own navigation, tracking movements, charging or settling tolls, determining exemptions or legal qualification. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Each child retains independent aggregate or documentary identity; no anonymous usage count establishes individual passage or financial effect. Proposed exemption and supplied receipt remain separate from reported charge. No actual coordinates, journeys or person data.

Exact direct owner-local child contracts: [`toll_location_reference.rs.md`](toll_location_reference.rs.md), [`toll_usage_observation.rs.md`](toll_usage_observation.rs.md), [`toll_charge_reference.rs.md`](toll_charge_reference.rs.md), [`toll_receipt_reference.rs.md`](toll_receipt_reference.rs.md), [`exemption_reference.rs.md`](exemption_reference.rs.md), [`toll_reconciliation.rs.md`](toll_reconciliation.rs.md).

# Integration

```text
anonymous historical aggregate and administrative toll documents
   ↓
toll read-side metadata facade
   ↓
administrative evidence reviewer
```

# Scalability

No semantic limit is imposed on aggregate report, charge and receipt document editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, AggregateReportRef, ChargeRef, DocumentRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingReport`, `ReceiptUnknown`, `ChargeScopeConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `TollReadRef`, `AnonymousAggregateReportRef`, `ChargeRef`, `ReceiptRef`, `ExemptionRef`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic usage-report aggregate 5 and separate administrative charge note USD3 without matching receipt. Facade reports aggregate 5 and charge note independently, settlement unknown; no individual passage, charge or payment. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-G](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-g); the reference explains the owner boundary but does not certify implementation.
