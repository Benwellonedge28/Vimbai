# Ownership

This file owns the proposed documentary acceptance case for manifest evidence attribution, scoped to the Store Move application (`tests/artifacts/manifest_verification.rs`). Architecture reference: `rust/apps/store-move/STORE-MOVE-DESIGN.md` line 3074; governing requirement SM-055. The pinned source `rust/apps/store-move/src/lib.rs` exposes cutover planning and migration receipt models; those existing types do not establish this proposed evidence gate.

# Does not own

This file does not own data extraction, storage mutation, credential handling, authorization, production migration, ledger operations, or enforcement. It specifies a synthetic-only evidence distinction. The application must preserve owner responsibility, including Database adapter storage and the admission decision of the authoritative Security/Access Control components.

# Invariants

- a manifest list, manifest integrity verdict and content completeness verdict are distinct metadata.
- A documentary or synthetic result cannot demonstrate a live move or authorize cutover.
- No new financial operation or authority follows from testing metadata.

# Integration

```text
synthetic owner-attributed manifest evidence attribution observation
    ↓
Store Move manifest_verification documentary case
    ↓
design verification reviewer
```

No real system, data transfer, store operation or security mechanism is involved in this acceptance design.

# Scalability

No semantic limit is imposed on manifest evidence labels. Synthetic cases may describe larger logical inventories without requiring real stores, records, or effects.

# Determinism

For the same invented evidence, required scope and owner labels, qualification has the same meaning. Reordering unrelated descriptions cannot turn missing evidence into success.

# Resource safety

Do not use production files, account data, financial histories, personal information, credentials, network endpoints or live connections. Fixtures are static invented descriptions only. The documentary comparator does not write, relocate or restore records.

# Errors

Content completeness status missing must remain a separately visible unresolved or failed documentary gate rather than a successful result. Evidence status must distinguish NotRun, Blocked, Failed and Pass; no migration result is invented.

# Serialization

Proposed synthetic fixture documentation records synthetic manifest reference and separate metadata/content verdicts. These fields are examples for evidence attribution, not a new database, protocol, or operative receipt schema.

# Testing

Proposed case `SM-DOC-MANIFEST-VERIFICATION-3074` — NotRun: Synthetic manifest M1 has manifest verdict Pass and content completeness NotRun. The evidence cannot claim verified content solely from manifest validity.

Acceptance checks the stated distinction only. Existing source and tests remain unchanged and are not claimed executed by this design.
