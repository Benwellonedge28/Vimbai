# Ownership

This file owns the proposed documentary acceptance case for rehearsal receipt description, scoped to the Store Move application (`tests/rehearsal/rehearsal_receipt.rs`). Architecture reference: `rust/apps/store-move/STORE-MOVE-DESIGN.md` line 3048; governing requirement SM-053 and SM-054. The pinned source `rust/apps/store-move/src/lib.rs` exposes cutover planning and migration receipt models; those existing types do not establish this proposed evidence gate.

# Does not own

This file does not own data extraction, storage mutation, credential handling, authorization, production migration, ledger operations, or enforcement. It specifies a synthetic-only evidence distinction. The application must preserve owner responsibility, including Database adapter storage and the admission decision of the authoritative Security/Access Control components.

# Invariants

- a rehearsal receipt describes nonproduction verification only, not production activation.
- A documentary or synthetic result cannot demonstrate a live move or authorize cutover.
- No new financial operation or authority follows from testing metadata.

# Integration

```text
synthetic owner-attributed rehearsal receipt description observation
    ↓
Store Move rehearsal_receipt documentary case
    ↓
design verification reviewer
```

No real system, data transfer, store operation or security mechanism is involved in this acceptance design.

# Scalability

No semantic limit is imposed on rehearsal receipt descriptions. Synthetic cases may describe larger logical inventories without requiring real stores, records, or effects.

# Determinism

For the same invented evidence, required scope and owner labels, qualification has the same meaning. Reordering unrelated descriptions cannot turn missing evidence into success.

# Resource safety

Do not use production files, account data, financial histories, personal information, credentials, network endpoints or live connections. Fixtures are static invented descriptions only. The documentary comparator does not write, relocate or restore records.

# Errors

Rehearsal scope or status ambiguous must remain a separately visible unresolved or failed documentary gate rather than a successful result. Evidence status must distinguish NotRun, Blocked, Failed and Pass; no migration result is invented.

# Serialization

Proposed synthetic fixture documentation records synthetic receipt reference, rehearsal scope, verification and activation labels. These fields are examples for evidence attribution, not a new database, protocol, or operative receipt schema.

# Testing

Proposed case `SM-DOC-REHEARSAL-RECEIPT-3048` — NotRun: Fictional receipt R1 is labeled rehearsal with verification Pass; production activation is NotRun. It cannot be presented as production-ready activation evidence.

Acceptance checks the stated distinction only. Existing source and tests remain unchanged and are not claimed executed by this design.
