# parsing/instant.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A day and a moment are read by `read_date` and `read_moment` in `vimbai_common::temporal`, which refuse what is not exact.

<!-- Calendar instant contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the instant contract in Calendar `parsing`. Planned Rust target: `src/parsing/instant.rs`. See pinned Calendar design at source line 794. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Require unambiguous offset/scale and preserve precision; do not normalize invalid text. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Explicit input syntax and interpretation profile
   ↓
Calendar instant contract
   ↓
Qualified temporal values
~~~

# Scalability

No semantic limit is imposed on eligible parsing records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by explicit profile/edition and parsed field order. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded parsers with checked length and typed failures, and never fill absent temporal required fields implicitly.

# Errors

Use typed InvalidSyntax / UnsupportedProfile / AmbiguousInput / PrecisionLoss outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `text`, `parse_profile`, `calendar_ref`, `precision`, `diagnostic`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Legacy and strict parsing (NotRun).** Common legacy instant parser may accept date-only/numeric inputs and replace malformed clock components with zero. Preserve its existing response at compatibility boundary. In a new strict profile, invalid clock text yields InvalidSyntax and missing zone must not be coerced into an instant unless an explicit compatible input rule permits it. Verify modern exact lossless encoding and precision-loss result; display locale cannot change interpretation. Verify the instant result tracks its own scoped evidence; an unavailable owner result stays unresolved.
