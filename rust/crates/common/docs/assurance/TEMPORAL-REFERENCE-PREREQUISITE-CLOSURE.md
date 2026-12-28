# Batch 104 — Temporal and reference foundation closure

## Evidence and boundaries
Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh clock.rs blob 7d656493ea94c194df5e14d12ef5bfac27a9383e and dates.rs blob c6a2e8b74659c24ef1981631cfe21b09d854d615. Clock returns f64 epoch seconds and substitutes zero on failure; its test assumes wall time cannot regress. day_of checks day 1–31, not month length. instant_of accepts nonfinite numeric strings, substitutes zero for malformed components and malformed offsets; written_at discards fractions. date_after and date_of use unchecked integer arithmetic. Preserve valid legacy date-only behaviour through compatibility, not authoritative parsing.

Common owns pure temporal types and reference selection; Calendar owns conventions and edition semantics; Runtime supplies clocks; Storage enforces durable immutable revisions and atomic activation; Accounting selects reporting policy; Ledger Core owns committed financial records. No ledger changes.

## Individual design dispositions (not admitted edges)
| FC | Registered path | Proposed contract refinement |
|---|---|---|
| FC-075 | `src/temporal/civil_date.rs` | Strict Gregorian civil date; reject impossible dates; delegate calendar-specific validation to FC-183. |
| FC-076 | `src/temporal/instant.rs` | Exact integer seconds plus fractional representation; no float epoch authority; checked range. |
| FC-077 | `src/temporal/duration.rs` | Signed exact elapsed duration, distinct from calendar periods; checked addition. |
| FC-078 | `src/temporal/offset.rs` | Validate offset components and declared profile; malformed offset is error, not UTC. |
| FC-079 | `src/temporal/interval.rs` | Half-open intervals with explicit unbounded endpoints; reject reversed bounds. |
| FC-080 | `src/temporal/parsing.rs` | Separate date, local datetime and instant parsers; require offset or explicit zone for instant. |
| FC-081 | `src/temporal/clocks/contract.rs` | Separate wall, monotonic and logical clock contracts; no implicit clock in pure calculations. |
| FC-082 | `src/temporal/clocks/supplied.rs` | Inject recorded clock evidence for replay; preserve precision and source. |
| FC-083 | `src/temporal/clocks/system.rs` | Runtime-backed system clock; typed unavailable on failure; never substitute epoch. |
| FC-179 | `src/calendar/business/adjustment.rs` | Business adjustment consumes immutable holiday edition and convention; bounded search. |
| FC-180 | `src/calendar/business/editions.rs` | Immutable holiday edition with authority, validity and recorded cutoff; missing edition unavailable. |
| FC-183 | `src/calendar/civil/validation.rs` | Validate month length and leap rules; reuse FC-075 rather than second arithmetic engine. |
| FC-184 | `src/calendar/compatibility/legacy.rs` | Preserve legacy date-only semantics explicitly; migrate invalid timestamp handling. |
| FC-186 | `src/calendar/day_count/conventions.rs` | Exact rational day count; explicit convention and endpoints; use FC-008. |
| FC-188 | `src/calendar/intervals/boundaries.rs` | Use FC-079 interval semantics; accounting chooses reporting policy. |
| FC-192 | `src/calendar/temporal/zones.rs` | Versioned zone transitions; ambiguous or nonexistent local time requires explicit resolution. |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | Separate occurred, effective, recorded and observed timestamps; no inferred equality. |
| FC-059 | `src/primitives/versions/comparison.rs` | Compare versions only within declared lineage; not publication ordering. |
| FC-060 | `src/primitives/versions/progression.rs` | Immutable successor relation; reject conflicting revision identities. |
| FC-064 | `src/primitives/ranges/bounds.rs` | Explicit inclusive/exclusive bound types; no sentinel epoch. |
| FC-065 | `src/primitives/ranges/intervals.rs` | Reuse bounds for reference validity; no independent temporal engine. |
| FC-067 | `src/primitives/values/presence.rs` | Distinguish absent, invalid, unavailable and present values. |

## Reference verification
Python calendar.monthrange compared with datetime.date acceptance for every day 1–31 in every month of years 2000–2399: 148,800 comparisons passed. Both are standard-library reference functions, not independent Rust implementations. No Rust tests executed.

## Reference selection contract
Select by namespace, identity, effective interval and recorded cutoff; retain immutable revision and provenance. A later correction must not alter an earlier as-known report. Equal eligible conflicting revisions yield ambiguity unless explicit versioned precedence resolves them. Missing offline edition is unavailable, not latest fallback. Atomic activation and durable storage are external responsibilities. Apply to all sixteen foundations; each specialist owns its semantic edition, not its own clock or storage engine.

## Acceptance vectors
1900-02-29 invalid; 2000-02-29 valid; 2026-02-31 invalid; NaN instant rejected; malformed offset rejected; 1970-01-01T02:00:00+02:00 equals epoch; adjacent half-open intervals do not overlap; wall clock rollback does not regress monotonic elapsed time; ambiguous local time requires resolution; Actual/360 for 30 days = 1/12; correction recorded after cutoff excluded; missing edition unavailable; conflicting equal-ranked editions ambiguous; failed activation preserves prior snapshot. These vectors are proposed, not executed except the calendar comparison above.

## Admission
22 contract refinements, no new admitted edges or status promotions. Existing 187 incomplete contracts remain pending. Package allocation, actual imports, Rust conformance, historical consumer migration and independent review remain open.
