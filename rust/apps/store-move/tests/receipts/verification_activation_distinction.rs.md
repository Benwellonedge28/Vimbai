# Ownership

This file owns the proposed documentary acceptance case for verification versus activation receipt meaning, scoped to the Store Move application (`tests/receipts/verification_activation_distinction.rs`). Architecture reference: `rust/apps/store-move/STORE-MOVE-DESIGN.md` line 3081; governing requirement SM-040 and SM-054. The pinned source `rust/apps/store-move/src/lib.rs` exposes cutover planning and migration receipt models; those existing types do not establish this proposed evidence gate.

# Does not own

This file does not own data extraction, storage mutation, credential handling, authorization, production migration, ledger operations, or enforcement. It specifies a synthetic-only evidence distinction. The application must preserve owner responsibility, including Database adapter storage and the admission decision of the authoritative Security/Access Control components.

# Invariants

- verification and activation are distinct; a receipt describing one is not evidence of the other.
- A documentary or synthetic result cannot demonstrate a live move or authorize cutover.
- No new financial operation or authority follows from testing metadata.

# Integration

```text
synthetic owner-attributed verification versus activation receipt meaning observation
    ↓
Store Move verification_activation_distinction documentary case
    ↓
design verification reviewer
```

No real system, data transfer, store operation or security mechanism is involved in this acceptance design.

# Scalability

No semantic limit is imposed on receipt summary records. Synthetic cases may describe larger logical inventories without requiring real stores, records, or effects.

# Determinism

For the same invented evidence, required scope and owner labels, qualification has the same meaning. Reordering unrelated descriptions cannot turn missing evidence into success.

# Resource safety

Do not use production files, account data, financial histories, personal information, credentials, network endpoints or live connections. Fixtures are static invented descriptions only. The documentary comparator does not write, relocate or restore records.

# Errors

Activation evidence missing or unrun must remain a separately visible unresolved or failed documentary gate rather than a successful result. Evidence status must distinguish NotRun, Blocked, Failed and Pass; no migration result is invented.

# Serialization

Proposed synthetic fixture documentation records synthetic receipt reference and separate documentary result statuses. These fields are examples for evidence attribution, not a new database, protocol, or operative receipt schema.

# Testing

Proposed case `SM-DOC-VERIFICATION-ACTIVATION-DISTINCTION-3081` — NotRun: A synthetic receipt says verification Pass and activation NotRun. A second says both Pass. The first must not be presented as activated.

Acceptance checks the stated distinction only. Existing source and tests remain unchanged and are not claimed executed by this design.
