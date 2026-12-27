# Common module authority and helper exports

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where the two differ, this section is right.

New modules are declared as they are built: `accumulation`, `compatibility`, `cryptography`, `encoding`, `errors`,
`foundation`, `monetary`, `numeric`, `primitives`, `temporal` and `validation`. Their tests are listed on their
own pages.

Since 2026-12-27 nothing here works in binary fractions: `numbers`, `py_round`, `py_round2` and `py_float_repr` are gone, and `favorable_adverse` takes
an exact amount. [deprecated_exports.rs](compatibility/deprecated_exports.rs.md) lists what does their work.

Pinned source: [rust/crates/common/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/lib.rs). Git blob `73ad8040a697df04af553b24bb660f5b624d1a4a`.

**Observed at the pin.** Root exports currency/dates/FX/Money and shared compatibility functions such as py_round2, favorable_adverse and py_float_repr.

**Implementation and preservation contract.** Preserve import paths and separation between compatibility f64 helpers and canonical exact Money; no application logging/auth/accounting dependency.

**Acceptance and floor.** Compile public import fixtures and retain rounding/text shape checks; no dependency on domains.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/common/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/lib.rs). Start at the pinned review anchor **mod clock**, line 4; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/common/src/lib.rs:4` (`pub mod clock;`): The Common facade declares the clock module separately from other shared primitives.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Retain each shared primitive result kind and explicit basis independently from neighboring helpers; a time read cannot imply a numeric or identity result.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/common/src/lib.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Mock clock result unavailable and exact decimal representation available; facade reports two distinct result types and no fabricated timestamp.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0870 · rust/crates/common/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/lib.rs.md)

Source Git blob: 73ad8040a697df04af553b24bb660f5b624d1a4a. Companion SHA-256: 937c5e110775084f91130b476baed7fb1bb09e357b2dcc93a493753440c37efb.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml): vimbai_common. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod clock, L4](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/lib.rs#L4)
- [mod currencies, L5](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/lib.rs#L5)
- [mod dates, L6](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/lib.rs#L6)

Local test declarations located: 2; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: src/lib.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## src/lib.rs — implementation contract

Status: D2 candidate; unclaimed local design, not frozen.
Source: `rust/crates/common/src/lib.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `73ad8040a697df04af553b24bb660f5b624d1a4a`. Complete source inspected. Proposed interfaces below are not existing APIs.

### Authority and existing exports
Exports twelve modules (clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, money, normal, numbers), plus service_id, Money and MoneyError. py_round/py_round2 duplicate numeric helpers; favorable_adverse classifies zero and NaN as Adverse; py_float_repr is compatibility formatting. with_id overwrites object id and silently ignores nonobjects. secret_from selects first nonempty trimmed VIMBAI_JWT_SECRET then JWT_SECRET; secret_from_environment reads process state. No key provenance, strength or rotation validation here.

### Proposed public boundary
Keep common as dependency-light shared vocabulary and pure computation. Reexport canonical validated types only after their owning contracts stabilize. Delegate approximate rounding to numbers, exact rounding to Money. Introduce explicit variance direction policy and typed Neutral/Invalid outcomes; preserve legacy labels only in versioned presentation adapters. with_id becomes fallible projection of committed identity; reject mismatched existing id and nonobject input. No authorization or persistence proof from JSON stamping. Move secret resolution to deployment bootstrap/key authority; common may expose opaque key reference interface only if dependency graph permits. Legacy environment adapter detects conflicting aliases, rejects invalid configured values, preserves secret bytes rather than silently trimming, redacts diagnostics, and resolves once at startup. Engine and sync consume same immutable key snapshot and rotation policy, not independent environment reads. Missing keys with existing state require recovery, not implicit regeneration.

### Integration and migration
Inventory all public symbols and downstream imports before deprecation; compatibility shims must be marked non-authoritative and cannot bypass verified financial or security paths. No reverse dependency on adapters, services or runtime. Compile-fail checks prevent construction of privileged evidence through common. Offline startup uses local authorized key provider. Fail closed on unavailable key, preserve unrelated calculation functionality. Resource budgets passed explicitly; no process-wide mutable policy. D4 blocked by consumer and nested instruction audit.

### Acceptance criteria
1. Public export inventory matches source and approved migration map.
2. Exact posting never uses py_round2.
3. Approximate rounding has one implementation authority.
4. Neutral and invalid variance inputs distinguishable.
5. Identity projection rejects conflicting IDs.
6. Nonobject projection fails explicitly.
7. Conflicting secret aliases fail startup without revealing values.
8. Engine and sync agree on key revision during rotation.
9. Common builds without storage or network dependency.
10. Legacy adapters cannot construct privileged verified evidence.
