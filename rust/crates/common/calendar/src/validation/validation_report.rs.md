# validation/validation_report.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Each type refuses what cannot be when it is made, so there is nothing to check afterwards.

<!-- Calendar validation report contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation report contract in Calendar `validation`. Planned Rust target: `src/validation/validation_report.rs`. See pinned Calendar design at source line 879. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Emit Passed/Failed/Blocked/NotRun separately; reference supported fixture and edition. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Staged temporal data and exact fixtures
   ↓
Calendar validation report contract
   ↓
Calendar semantic acceptance
~~~

# Scalability

No semantic limit is imposed on eligible validation records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned fixture edition and stable ordered issue identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Isolate seeded fixtures; capture bounded memory/CPU results and avoid unverified external data.

# Errors

Use typed FixtureInvalid / SemanticMismatch / CoverageMissing / NotRun outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `check_ref`, `snapshot_ref`, `expected`, `observed`, `disposition`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Measurable readiness (NotRun).** Use seeded Civil, IANA fixture, Fiscal and schedule cases to test pinned coverage, disambiguation, exact rounding policy and deterministic bounded pages. Compare optimized index and iterator output against qualified reference fixture before measuring. Record actual fixture, source data edition, software pin, platform and coverage; unrun scenarios remain NotRun. Verify the validation report result tracks its own scoped evidence; an unavailable owner result stays unresolved.
