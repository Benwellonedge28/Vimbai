# assurance.rs design contract

**Contract:** TRUST8-025 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/wire/src/assurance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Map exact typed assurance claims and limitations across versions preserving provenance; verification and authority stay external.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WireAssuranceUnsupported refuses unknown mandatory attribute or uncertain scope. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-025-A1

Qualified envelope roundtrips; changed scope cannot qualify protected work. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/wire/src/assurance.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/assurance.rs). Start at the pinned review anchor **struct ExpenditureDto**, line 41; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/adapters/wire/src/assurance.rs:41` (`pub struct ExpenditureDto {`): Wire layer declares an expenditure input DTO for passing caller-supplied data to calculation functions.

Revision 54 source observation at 2187ba166dcc (blob ddaff2e7f8ddd9c0d5d11b551d2f6b2ca497d3a9): JSON transport exposes regulatory, tax-risk and grant DTOs separately.

Proposed protected behavior: Reject missing required scope/evidence on the protected envelope; retain legacy wire DTOs for compatibility and never derive authorization from caller-provided fields.

Revision 53 source observation at 2187ba166dcc (blob ddaff2e7f8ddd9c0d5d11b551d2f6b2ca497d3a9): Wire includes group consolidation, acquisition and buyout APIs.

Proposed protected behavior: Protected exact representation and receipt types stay distinct from compatibility serialized candidates.

Revision 48 source observation at 2187ba166dcc (blob ddaff2e7f8ddd9c0d5d11b551d2f6b2ca497d3a9): Separate VAT, tax provision and XBRL JSON functions exist.

Proposed protected behavior: Negotiate protected schema and exact decimal strings, keep successful serialization separate from filed/verified data status.

Revision 43 source observation at 2187ba166dcc (blob ddaff2e7f8ddd9c0d5d11b551d2f6b2ca497d3a9): Assurance contains legacy DTO conversion and XBRL JSON function.

Proposed protected behavior: Tests must bind semantic source manifest, rendered bytes and approved schema separately; successful serialization does not validate external filing.

Revision 36 source observation at 2187ba166dcc (blob ddaff2e7f8ddd9c0d5d11b551d2f6b2ca497d3a9): PensionDto uses f64 fields, defaults actual_return to zero, and lowers to group_accounting.

Proposed protected behavior: Protected parsing must preserve field presence before mapping; reject numeric scalar if exact decimal-string input required. Do not silently dispatch protected inputs to legacy engine.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Retain DTO input source identity and original field presence separately from derived results; serialization alone cannot qualify expense evidence or review.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/adapters/wire/src/assurance.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

Protected representation: Use tagged Observed(decimal, evidence), Missing, Withheld values. Unknown schema or unknown value tag is an explicit error.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Synthetic DTO has an amount but absent source evidence; response identifies supplied input and leaves verified expense evidence unresolved.

Proposed acceptance IDs ASX14, ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs GCX06, GCX11, GCX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC04, TC11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX07, DX12, DX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IP07, IP08, IP15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0655 · rust/crates/adapters/wire/src/assurance.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/assurance.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/assurance.rs.md)

Source Git blob: ddaff2e7f8ddd9c0d5d11b551d2f6b2ca497d3a9. Companion SHA-256: 8e71fa8b5fe102d3d15961b5c84d3a4eda49fe93f71185f0213d530ebe9234f6.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/Cargo.toml): vimbai_bridge. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct ExpenditureDto, L41](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/assurance.rs#L41)
- [struct CreditDto, L52](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/assurance.rs#L52)
- [fn credit_json, L64](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/wire/src/assurance.rs#L64)

Local test declarations located: 9; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
