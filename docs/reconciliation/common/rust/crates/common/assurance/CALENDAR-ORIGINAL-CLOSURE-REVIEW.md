# Batch 79 — Calendar original closure review

Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Original calendar/CALENDAR-DESIGN.md blob 94e7f702d5e14c2a68409efc01699015f4f31e11; src/dates.rs blob c6a2e8b74659c24ef1981631cfe21b09d854d615. Reviewed opening 8,500 characters of each. No full clause comparison or fresh consumer inspection. Proposed package not approved.

## Existing findings and proposed dispositions
| Finding | Boundary and acceptance |
|---|---|
| OVL-053 | Calendar validates actual month length and leap rules; reject 2026-02-29 and 2026-04-31. |
| OVL-057 | Internationalisation renders typed dates; locale cannot change epoch or calendar identity. |
| OVL-068 | Treasury owns forecast and runway; Calendar expands recurrence with explicit month-end convention; test monthly and annual cash flows. |
| OVL-107 | Platform distributes immutable calendar editions; Calendar validates semantics; replay old holiday edition offline. |
| OVL-112 | Runtime executes, Automation owns missed-run policy; Calendar supplies exact occurrence instant; distinct submicrosecond instants must not silently collide. Preserve legacy run identifiers. |
| OVL-120 | Accounting owns fiscal periods, Books supplies configuration; Calendar validates boundaries; non-calendar fiscal years and invalid period rejection. |
| OVL-228 | Database requires validated effective date and period identity for commit; missing date must not bypass closure. Concurrent closure test belongs to database/application. |
| OVL-234 | Accounting owns period history; Calendar supplies ordered validated boundaries; no gaps or overlaps where policy requires continuity. |
| OVL-243 | Accounting owns prepayment recognition; Contracts supplies terms; Calendar computes schedule; exact allocation and final residual belong to monetary owner. |

## Concrete temporal contracts
- Separate civil date, local date-time, instant, duration, calendar period and occurrence identity. No implicit conversion between them. Preserve written business date semantics in legacy ageing adapters.
- Gregorian leap vectors: 1900-02-29 invalid, 2000-02-29 valid; 2024-02-28 plus one day equals 2024-02-29. Reject malformed components and nonfinite epoch values. Checked arithmetic returns typed range error rather than wrapping or panicking.
- Exact instant representation with declared resolution and range; reject unsupported precision or explicitly preserve residual. Offset +02:00 at local midnight maps to previous UTC day at 22:00. Missing offset requires explicit interpretation policy. DST gap and fold require explicit resolution and pinned zone edition.
- Recurrence: January 31 monthly under end-of-month policy yields February 28 in 2026 then March 31; reject ambiguous policy rather than silently drifting. Business-day adjustment and day-count conventions have independent identities; Actual/360 for 30 actual days equals 1/12 exactly. Holiday revision must not alter historical occurrence evidence.
- Reporting windows use explicit half-open bounds [start,end); adjacent windows partition events without double count. Calendar does not close periods or post journals. Runtime supplies wall and monotonic clocks separately; distributed order is not inferred from wall time.
- Existing dates.rs accepts invalid civil days, nonfinite numeric instants, malformed clock components as zero and unchecked arithmetic. Introduce checked adapters and differential fixtures; historical malformed values require quarantine or documented correction, never silent normalization. Original proposes clock/system.rs; retain clock acquisition outside pure Calendar under collective ownership rules.

## Closure gates
Nine existing findings receive proposed dispositions, not closure. Bind existing FC prerequisites after package decision, compare full original clauses, inspect actual consumers and execute independent conformance. No new FC or graph edges, no source edits or tests. D4 unverified.
