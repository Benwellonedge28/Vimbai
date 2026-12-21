# Ownership

This file owns integrated acceptance for the 468 new Calendar companions pinned at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. These are proposed runtime scenarios, not completed implementation.

# Does not own

This file does not own legal working-day determinations, Accounting close, package approval, deployment, or existing Common caller behavior.

# Invariants

At the pin, Common [dates.rs](../src/dates.rs) exports Gregorian and legacy epoch/instant helpers, including a permissive floating instant parser. Common [clock.rs](../src/clock.rs) retains a legacy floating moment fallback and separately exposes exact microseconds as an optional reading. Keep these existing APIs while defining strict portable and versioned Calendar contracts. The Calendar directory at this pin contains design only.

# Integration

```text
Pinned owner contracts, fixtures and legacy outputs
   ↓
Calendar independent acceptance
   ↓
implementation and upgrade gate
```

Implement in phases: exact temporal types and legacy adapters; versioned registry and zone/calendar conversion; business-day/schedules; controlled data activation and regression. Never activate a migrated writer before matching independently verified owner evidence.

# Scalability

No semantic limit is imposed on legitimate amounts of records or eligible quantities. Measure representative workloads with policy-limited buffers and explicit continuation.

# Determinism

Pin rule edition, effective/recorded time, scopes and exact fixture arithmetic. Persist seeds and compare original and corrected editions separately.

# Resource safety

Use isolated fixtures and approved calendar datasets; do not mutate live registries or report clocks as synchronized without evidence.

# Errors

Track NotRun, Blocked, Failed and Passed distinctly. A passing documentation gate does not promote a proposed runtime fixture.

# Serialization

Serialize exact signed temporal coordinates or rational fractions, source edition, precision and explicit coverage. Unknown is never Unix epoch.

# Testing

## Handoff qualification

Synthetic spring gap produces no candidates; fall fold produces two; only explicit clamping converts January 31 to leap-year February 29.

Pinned owner: `rust/crates/common/calendar/CALENDAR-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## D140-A

**Civil arithmetic, interval and clock compatibility (NotRun).** Using proleptic Gregorian fixture and positive month step, 2024-01-31 plus one month with explicit clamp resolves 2024-02-29; reject policy yields InvalidDay. The half-open interval [Jan 31, Feb 29) excludes Feb 29. At integer representability edge, report overflow rather than wrap. Inject unavailable clock: preserve legacy adapter response but qualified observation is unavailable, not the epoch.

## D140-B

**Synthetic timezone fold, gap and unavailable history (NotRun).** Use fixture Zone/Test with offset +01 to +02 at 2025-03-30 01:00Z and +02 to +01 at 2025-10-26 01:00Z. Local 2025-03-30 02:30 has no candidate. Local 2025-10-26 02:30 has exactly 00:30Z and 01:30Z; Reject yields ambiguous and named Earlier/Later selects expressly. A Gregorian-reform or leap time outside verified dataset coverage stays unsupported, not silently interpreted by system defaults.

## D140-C

**Business calendar, working cutoff and exact year fraction (NotRun).** In fixture Monday–Friday calendar, March 31 2025 is a declared holiday. Following resolves April 1; Modified Following resolves March 28. An authorized shortened workday closes at noon with explicit inclusive/exclusive policy, not automatic full-day status for every operation. For qualified Actual/360 with exactly 30 eligible actual days, retain exact rational 1/12 and basis metadata.

## D140-D

**Causal recurrence and fiscal/schedule distinctions (NotRun).** Fiscal year fixture defines approved 4-4-5 repeated blocks and attaches 53rd week to last fiscal period via versioned policy. Separate early/late stubs from displayed adjusted dates. Two consecutive nominal dates can share one adjusted date under declared rule and must retain separate IDs. With explicit recurrence exclusion and finite endpoint, full and paged expansion must yield exactly the same ordered IDs.

## D140-E

**Legacy and strict parsing (NotRun).** Common legacy instant parser may accept date-only/numeric inputs and replace malformed clock components with zero. Preserve its existing response at compatibility boundary. In a new strict profile, invalid clock text yields InvalidSyntax and missing zone must not be coerced into an instant unless an explicit compatible input rule permits it. Verify modern exact lossless encoding and precision-loss result; display locale cannot change interpretation.

## D140-F

**Staged activation, reproducibility and approved artifact integrity (NotRun).** Prepare a candidate Calendar dataset with same row count as current but an unresolved timezone reference; block activation even with successful artifact integrity validation. An approved edition only becomes active after complete validation. Readers pinned to old edition reproduce original dates even after publication; new calls use explicit selected edition. Inject interruption immediately before/after active pointer change and reconcile original operation without duplicating update.

## D140-G

**Measurable readiness (NotRun).** Use seeded Civil, IANA fixture, Fiscal and schedule cases to test pinned coverage, disambiguation, exact rounding policy and deterministic bounded pages. Compare optimized index and iterator output against qualified reference fixture before measuring. Record actual fixture, source data edition, software pin, platform and coverage; unrun scenarios remain NotRun.
