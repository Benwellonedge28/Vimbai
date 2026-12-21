# Ownership

This file owns the proposed documentary acceptance case for historical relationship completeness, scoped to the Store Move application (`tests/consistency/relationship_completeness.rs`). Architecture reference: `rust/apps/store-move/STORE-MOVE-DESIGN.md` line 3012; governing requirement SM-027. The pinned source `rust/apps/store-move/src/lib.rs` exposes cutover planning and migration receipt models; those existing types do not establish this proposed evidence gate.

# Does not own

This file does not own data extraction, storage mutation, credential handling, authorization, production migration, ledger operations, or enforcement. It specifies a synthetic-only evidence distinction. The application must preserve owner responsibility, including Database adapter storage and the admission decision of the authoritative Security/Access Control components.

# Invariants

- a matched record inventory cannot establish equivalent relationships.
- A documentary or synthetic result cannot demonstrate a live move or authorize cutover.
- No new financial operation or authority follows from testing metadata.

# Integration

```text
synthetic owner-attributed historical relationship completeness observation
    ↓
Store Move relationship_completeness documentary case
    ↓
design verification reviewer
```

No real system, data transfer, store operation or security mechanism is involved in this acceptance design.

# Scalability

No semantic limit is imposed on relationship reference entries. Synthetic cases may describe larger logical inventories without requiring real stores, records, or effects.

# Determinism

For the same invented evidence, required scope and owner labels, qualification has the same meaning. Reordering unrelated descriptions cannot turn missing evidence into success.

# Resource safety

Do not use production files, account data, financial histories, personal information, credentials, network endpoints or live connections. Fixtures are static invented descriptions only. The documentary comparator does not write, relocate or restore records.

# Errors

Relationship endpoint difference must remain a separately visible unresolved or failed documentary gate rather than a successful result. Evidence status must distinguish NotRun, Blocked, Failed and Pass; no migration result is invented.

# Serialization

Proposed synthetic fixture documentation records synthetic endpoint reference pairs, relationship kind, owner verdict. These fields are examples for evidence attribution, not a new database, protocol, or operative receipt schema.

# Testing

Proposed case `SM-DOC-RELATIONSHIP-COMPLETENESS-3012` — NotRun: Synthetic records A,B,C appear on both sides; source relationship A→B is absent from destination, which reports A→C. The relationship discrepancy is not erased by equal counts.

Acceptance checks the stated distinction only. Existing source and tests remain unchanged and are not claimed executed by this design.
