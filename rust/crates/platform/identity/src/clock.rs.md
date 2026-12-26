# clock.rs

**Contract:** TRUST5-105 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/clock.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Pass checked observed time under configured uncertainty and use deterministic test clock for boundaries.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

IdentityClockUnqualified cannot extend expiry.

## Acceptance fixture TRUST5-105-A1

Exclusive expiration boundary is identical in challenge and session verification fixtures.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/clock.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/clock.rs). Start at the pinned review anchor **const MICROSECONDS_PER_HOUR**, line 6; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/identity/src/clock.rs:27` (`pub fn to_iso(micros: i64) -> String {`): The timestamp formatting boundary receives an explicit microsecond value and returns ISO text.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Administrative metadata preserves exact original timestamp and precision separately from formatted local presentation; formatting cannot establish an action outcome.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/clock.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic record timestamp T is rendered in two display shapes; retain the same original microsecond identity and separate supplied outcome.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1661 · rust/crates/platform/identity/src/clock.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/clock.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/clock.rs.md)

Source Git blob: 96a0ec3a76ca9d22c64351a46bd2f4caff5744a5. Companion SHA-256: e6b6b508ecda165724eb681ff24efeae3d73d78d0b3120fc45dd17ee4a15d52c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const MICROSECONDS_PER_HOUR, L6](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/clock.rs#L6)
- [const MICROS_PER_SECOND, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/clock.rs#L8)
- [const MICROS_PER_DAY, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/clock.rs#L9)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Identity clock — implementation specification

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Identity clock — implementation specification
Status: D2 candidate; target D4. Source blob 96a0ec3a76ca9d22c64351a46bd2f4caff5744a5.
Authority: identity claims design; owns pure UTC conversion, not clock acquisition, fiscal calendars or expiry policy.

### Interface and representation
Retain `MICROSECONDS_PER_HOUR: i64`, `parse_iso(&str)->Option<i64>` and `to_iso(i64)->String` as compatibility adapters. Add `parse_checked(&str)->Result<i64,TimeError>` and `format_checked(i64)->Result<String,TimeError>`. Proposed `TimeError` variants: Syntax, Calendar, Precision, Overflow, UnsupportedOffset. No clock reads or globals. UTC Unix microseconds are signed; duration arithmetic uses checked addition/subtraction. Consumers must not interpret parse failure as epoch or unlimited validity.

### Algorithm
Accept ASCII YYYY-MM-DDTHH:MM:SS with optional 1–6 fractional digits and exactly one Z or +00:00 suffix. Legacy suffixless inputs are accepted only through an explicitly versioned migration parser, never credential validation. Reject date-only, leap seconds, non-UTC offsets, extra fields and invalid month/day/hour/minute/second. Validate Gregorian leap years (divisible by 4 except centuries unless divisible by 400). Convert civil date using existing era algorithm with i128 intermediates and checked conversion to i64. Right-pad fractional digits by multiplication, never slice unvalidated UTF-8. Canonical output uses UTC +00:00 and six fractional digits if nonzero. Extended signed years must be supported by a separately documented version or rejected by checked formatting; retain existing to_iso only for legacy display. No silent precision truncation. No arbitrary operational date cutoff; representational bounds and wire grammar are explicit.

### Integration and failure
Identity runtime supplies trusted wall-clock evidence; elapsed session time requires monotonic runtime evidence. Clock rollback or unavailable trustworthy time blocks new security grants, not unrelated Books. Offline expiry cannot be extended by changing local wall clock. Pure conversion is stateless and needs no network, keys, storage or recovery. No personal data in errors. Resource use is linear in bounded input inspection; reject excessive input using grammar length, not an arbitrary business ceiling. No unsafe code.

### Acceptance
C1 epoch parses to 0; C2 1969-12-31T23:59:59.999999Z parses to -1; C3 2000-02-29 accepted, 1900-02-29 rejected; C4 invalid month/day/hour and extra colon rejected; C5 Unicode fraction and seven digits rejected without panic; C6 duplicate suffix rejected; C7 overflow returns error in debug and release; C8 checked format/parse roundtrip for supported range; C9 fuzz arbitrary UTF-8 with no panic; C10 clock rollback integration denies expired grants. Unit/property/fuzz tests and consumer migration required before D4; exact consumers and canonical common time types not yet audited.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/clock.rs.md`. This compatibility pointer defines no requirements.
