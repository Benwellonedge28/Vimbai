# Ownership

This file owns requirements for Manufacturing `bill_of_materials/explosion`. Planned Rust target: `src/bill_of_materials/explosion/requirements.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md:611](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md#L611).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Net independently selected valid revisions, exact units and approved planning scope. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

**File-specific invariant:** An ordinary stationery administrative inventory-estimate report links externally approved demand document, reviewed source edition, exact commercial quantity and native unit; no component selection, construction formula or physical method.

# Integration

```text
approved ordinary component metadata owners
   ↓
requirements
   ↓
inventory and administrative planning
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by product edition and component occurrence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for civil product edition, scoped component ref, exact amount/unit and validity. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [M132-F](../../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-f) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Hypothetical stationery inventory report R1 states requested 12 paper packs, independently reviewed available 9, and known shortage 3. Reader keeps report metadata distinct from actual issue and stock mutation; incompatible units remain unresolved.

Original acceptance trace: `rust/crates/domains/manufacturing/MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-f`. This is design qualification only; execution and owner acceptance remain NotRun.


## Reconciled original archived contract (NotRun)

Original archive path: `rust/crates/domains/manufacturing/src/bill_of_materials/explosion/bom-explosion-requirements.rs.md`. Original archive SHA-256: `f39d39a41ce0a6489fed77e2e60e4dc8220b814fba3bf276d9fa959c9997d2d8`. Exact owning master location: `rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md:611`. Original named acceptance references: `PMX06`, `PMX10`.

**File-specific invariant:** The old descriptive alias refers to the same canonical read-only ordinary stationery material-needs estimate, not a new module. An externally supplied estimate references one fixed document edition and independent administrative reservation reference, with incomplete coverage explicit. No construction formula, component selection, physical processing or stock change.

**Proposed isolated fixture (NotRun):** Fixture stationery estimate E1 reports requested twelve paper packs; independent reservation document shows five and an unmatched second reference. Reader displays requested twelve, independently reported five and incomplete coverage, not netted actual use or stock mutation.

No runtime, legal, safety or financial qualification inferred.
