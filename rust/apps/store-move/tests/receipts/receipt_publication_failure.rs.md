# Ownership

This file owns the proposed documentary acceptance case for receipt publication evidence, scoped to the Store Move application (`tests/receipts/receipt_publication_failure.rs`). Architecture reference: `rust/apps/store-move/STORE-MOVE-DESIGN.md` line 3080; governing requirement SM-039 and SM-055. The pinned source `rust/apps/store-move/src/lib.rs` exposes cutover planning and migration receipt models; those existing types do not establish this proposed evidence gate.

# Does not own

This file does not own data extraction, storage mutation, credential handling, authorization, production migration, ledger operations, or enforcement. It specifies a synthetic-only evidence distinction. The application must preserve owner responsibility, including Database adapter storage and the admission decision of the authoritative Security/Access Control components.

# Invariants

- a produced report and published receipt are distinct actions; a publication failure cannot certify successful availability.
- A documentary or synthetic result cannot demonstrate a live move or authorize cutover.
- No new financial operation or authority follows from testing metadata.

# Integration

```text
synthetic owner-attributed receipt publication evidence observation
    ↓
Store Move receipt_publication_failure documentary case
    ↓
design verification reviewer
```

No real system, data transfer, store operation or security mechanism is involved in this acceptance design.

# Scalability

No semantic limit is imposed on receipt status observations. Synthetic cases may describe larger logical inventories without requiring real stores, records, or effects.

# Determinism

For the same invented evidence, required scope and owner labels, qualification has the same meaning. Reordering unrelated descriptions cannot turn missing evidence into success.

# Resource safety

Do not use production files, account data, financial histories, personal information, credentials, network endpoints or live connections. Fixtures are static invented descriptions only. The documentary comparator does not write, relocate or restore records.

# Errors

Publication evidence missing or Failed must remain a separately visible unresolved or failed documentary gate rather than a successful result. Evidence status must distinguish NotRun, Blocked, Failed and Pass; no migration result is invented.

# Serialization

Proposed synthetic fixture documentation records receipt reference, production status and publication status. These fields are examples for evidence attribution, not a new database, protocol, or operative receipt schema.

# Testing

Proposed case `SM-DOC-RECEIPT-PUBLICATION-FAILURE-3080` — NotRun: Mock receipt R1 has produced=yes, publication=Failed. R2 has produced=yes, publication=Pass. The first remains publication failure even if its content verdict is identical.

Acceptance checks the stated distinction only. Existing source and tests remain unchanged and are not claimed executed by this design.
