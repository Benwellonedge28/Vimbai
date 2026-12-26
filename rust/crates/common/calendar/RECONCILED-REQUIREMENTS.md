> **Second half of the design, not a rival to it.** [CALENDAR-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Calendar — authoritative consolidated design (B392)

Status: individual design consolidation complete; collective qualification and owner approval pending. Not implementation admission or D4 certification.

## Controlling interpretation

The retained OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 G3 routes remain controlling. ADR-003/R1 govern package placement; retain root-internal modules by default. Historical standalone package proposals, directory trees and signatures are not approvals. Later reviewed recovery evidence supersedes historical inspection-status statements, not canonical contracts. Any unresolved conflict must be recorded at collective qualification rather than silently resolved by this document.

Calendar owns calendar-specific civil validation, calendar conversions, zone interpretation, business calendars, day counts, recurrence and schedule date semantics. Root Common owns generic exact temporal primitives, checked arithmetic, interval algebra and clock contracts. Runtime acquires clocks and executes work; Automation owns scheduling policy; Accounting owns fiscal policy and recognition; Ledger Core owns recording. No hardcoded consumers, reverse dependencies or registration requirements. Generic date computation is independent of monetisation, posting and period closure. No network, persistence or authorisation engine. Safe Rust, immutable versioned evidence, explicit budgets and typed failures. No implicit host time, locale, weekend, holiday coverage, rounding or ambiguity resolution. Preserve original historical bytes and legacy interfaces until approved migration.

## Evidence and qualification

Original source pinned at 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 94e7f702d5e14c2a68409efc01699015f4f31e11; 104705 characters, 63 sections previously inspected B268–274. This document consolidates semantic digests, not verbatim original source. Earlier partial audits are historical evidence. All 37 acceptance criteria retained (29 independent, 8 external/system); 13 invariants, 23 suites, 14 regression expectations, 19 documentation headings. No tests executed. All seven implementation gates remain open. FC179–192 contain seven functional and seven assembly contracts. Expanded original logical capabilities without canonical executable ownership remain candidates for collective gap review, not admitted files.

## Retained evidence index
- `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-CLOSURE-REVIEW.md` — SHA-256 `5e6863b6a3b31ee705bc81a848feb3b4b10c5579cc7d9452b1bd760332527453`
- `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-01.md` — SHA-256 `98883206126da52da9f077f718f1de3f04c33cd2b6f20c6c15f0de9a0a3638ac`
- `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-02.md` — SHA-256 `7c744d02c8af3762db64e0c5ce77b568e12257f6ea7b9b959e541d586153ad94`
- `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-03.md` — SHA-256 `292c9f20a21c9b4532ca477a08535238e0d5ae262bac60efd85c52aa18919e01`
- `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-04.md` — SHA-256 `a28c0eb83eaed37b182a92e9294b2e9f9c6b0383d7a87280a0e98e454d6e1496`
- `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-05.md` — SHA-256 `4c6a7138bd701eb65a92847e7890f88741835f26aff76b2efc26792de883c5ab`
- `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-06.md` — SHA-256 `0f0a2e0bfdd0434667dea34208a8f787a57b885bd65f70499e7d838c0f7d61fc`
- `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-07.md` — SHA-256 `0d0e787d47f2241098f36f8c5d83632c2e4819c097564e123dc9988bd7f35874`
- `common/rust/crates/common/calendar/RECONCILIATION-WORKING.md` — SHA-256 `654c3bcb5c8fb5778eafe5fbbd5c662fb5a6d6c4631f00956c0fb18a78375e8a`
- `common/rust/crates/common/specifications/calendar/TEMPORAL-CONVENTIONS.md` — SHA-256 `a121b2a948fcd9ae913ab189eafc159314589a8cfc4a6280cf94dc5346075e78`
- `common/rust/crates/common/specifications/calendar/TEMPORAL-REPLAY-CONTRACT.md` — SHA-256 `259cb38f04a1e5628c32a37a4326cddb0ca42dff8fff178d7d153ef05a02326a`

---

## Retained evidence: CALENDAR-ORIGINAL-CLOSURE-REVIEW.md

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


---

## Retained evidence: CALENDAR-ORIGINAL-RECOVERY-01.md

# Calendar original recovery 01 — B268
Source: rust/crates/common/calendar/CALENDAR-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 94e7f702d5e14c2a68409efc01699015f4f31e11. Characters 1–15000 of 104705; next offset 15001. Historical baseline d2dfa33deb1f37c60d475498d32d067567f9330c. Semantic digest, not verbatim recovery.

Original objectives: universality, precision, determinism, extensibility, historical integrity, offline-first, sovereignty, localisation, scalability, interoperability, security, resilience, concurrency, modularity, longevity, privacy, accessibility, safety. Calendar systems, holidays, business days, financial years, time zones and historical rules must not be hardcoded to consumers. Proposed vimbai_calendar package remains unapproved under ADR-003/R1.

Historical source findings (not fresh audit): dates.rs and clock.rs expose month_of, day_of, days_between, date_of, date_after, civil_day, instant_of, first_of_next_month, month_before, split_offset, written_at, moment. Original destinations propose civil/month, conversion/epoch_day, arithmetic/difference, arithmetic/addition, systems/gregorian/algorithm, parsing/instant, boundaries/month, arithmetic/months, parsing/offset, formatting/instant, clock/system. Preserve legacy facades until approved migration. Documented defects: incomplete month length validation, float epoch seconds and nonfinite values, malformed clock fields default zero, incomplete hour24/second semantics, invalid offsets default UTC, unchecked date addition and extreme epoch arithmetic, fallback month/year, discarded fractional seconds, pre-epoch clock returns zero, wall clock assumed monotonic, implicit Gregorian and fixed offsets. Distinguish valid pre-epoch instant from clock failure.

Proposed reconciliation: root owns exact instant/duration/offset/interval and clock contracts; Calendar owns calendar systems, historical rules, regional zone interpretation, business days, holidays, recurrence descriptions and day-count conventions. Single implementation per operation; physical ownership pending. Financial year boundaries computed under supplied definitions; accounting period closing/reopening and recognition external. Runtime/Automation execute schedules, Financial Mathematics computes interest, Jurisdiction owns jurisdiction identities, Ledger Core unchanged. Original accounting/assets/finance/ledger examples retained as migration evidence only, not reverse dependencies or consumer registrations. Original source lists periods.rs, depreciation.rs, accruals.rs, cash_flow_schedule.rs, asset_schedule.rs, payback_period.rs and ledger-core lib.rs; inspection levels varied historically.

Candidate Gregorian vectors: 2024-02-29 and 2000-02-29 valid; 2026-02-29, 2026-02-30, 1900-02-29 and 2026-04-31 invalid; 1969-12-31 valid. Expected results only, no Rust tests run. No new dependency edges or implementation admission. All seven implementation gates remain open.


---

## Retained evidence: CALENDAR-ORIGINAL-RECOVERY-02.md

# Calendar original recovery 02 — B269
Source: rust/crates/common/calendar/CALENDAR-DESIGN.md; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 94e7f702d5e14c2a68409efc01699015f4f31e11; characters 15001–30000 of 104705. Next offset 30001. Semantic digest, not verbatim source.

## Recovered scope
Calendar computes temporal relationships, not financial consequences. Original ownership includes calendar systems, validation, time representation, timezone conversion, arithmetic, business days, holidays, financial calendars, recurrence, schedule date generation, day counts, intervals and fiscal boundaries. Accounting owns closing/reopening; Assets depreciation amounts; Financial Mathematics interest; Financial Instruments terms and cashflows; Valuation present value (algorithm allocation remains subject to collective reconciliation); Taxation filing obligations; Payroll payroll; business domains attendance; Runtime execution; Jurisdiction territories; Currency denominations; Money arithmetic; Ledger/Accounting journals; storage/ledger ordering; Security access; distributed infrastructure consensus; storage persistence.

Coverage: Gregorian, proleptic Gregorian, Julian, Revised Julian, Islamic Hijri, Umm al-Qura, Hebrew, Persian Solar Hijri, Ethiopian, Coptic, Chinese, Japanese, Buddhist, Indian National Saka, Vikram Samvat, Bengali, Nepali Bikram Sambat, Tibetan, Bahai, Armenian, Burmese, Korean, Vietnamese, ISO week-date, historical, indigenous and custom. Distinct algorithm variants require distinct definition identities. Observed and predicted dates must remain distinct. No claim of collected universal data.

Temporal concepts: civil date, local time, local datetime, instant, UTC offset, timezone, duration, calendar period, date interval, instant interval, business day, financial period, fiscal year, recurrence, schedule, clock reading, temporal uncertainty. Month not fixed 30 days; local day not fixed 24 hours; offset not zone.

## Proposed tree recovered
- identity: calendar_id, calendar_definition_id, timezone_id, business_calendar_id, fiscal_calendar_id, holiday_calendar_id, convention_id, snapshot_id, namespace.
- primitives: epoch_day, instant, duration, time_of_day, utc_offset, precision, time_scale, uncertainty, checked_arithmetic.
- civil: date, datetime, year, month, week, weekday, day, era, leap_year, ordinal_date, week_date, validation.
- systems: calendar_system, calendar_definition, calendar_algorithm, calendar_capabilities, calendar_variant; gregorian (algorithm, leap_year, historical_reform), julian (algorithm, conversion), islamic (tabular, umm_al_qura, observational, variant), hebrew (algorithm, leap_month), persian (arithmetic, astronomical_reference), chinese (lunisolar, leap_month, published_dates), ethiopian/coptic (algorithm), japanese/buddhist (era_mapping), indian (saka, regional_variants), historical (reform, transition, historical_mapping), tabulated (date_table, coverage, lookup), custom (definition, declarative_rules, cycle, intercalation, validation).
- conversion: epoch_day, calendar_conversion, instant_conversion, local_conversion, offset_conversion, era_conversion, ordinal_conversion, conversion_result.
- arithmetic: addition, subtraction, difference, years, months, weeks, days, duration, month_end, overflow, adjustment_policy.
- boundaries: year, quarter, month, week, day, hour, minute, custom.
- intervals: date_interval, instant_interval, bound, containment, intersection, union, difference, partition, validation.
- timezones: timezone, timezone_definition, timezone_version, zoned_datetime, transition, daylight_saving, fixed_offset, historical_offset, local_resolution, ambiguous_time, nonexistent_time, alias, jurisdiction_mapping; iana (tzdb_version, tzif_reader, transition_table, zone_index, validation).
- time_scales: utc, tai, unix, gps, leap_second, leap_second_table, scale_conversion.
- clock: clock, system, monotonic, fixed, simulated, observation, uncertainty, clock_quality, clock_error.
- holidays: holiday, holiday_definition, holiday_calendar, holiday_category, holiday_status, observance, substitution, jurisdiction_scope, exceptional_closure; rules (fixed_date, relative_date, weekday_occurrence, easter, lunar_reference, calendar_reference, published_date, one_off); resolution (resolver, precedence, observed_date, conflict).
- business_days: business_calendar, business_calendar_definition, working_week, weekend_rule, working_day, non_working_day, partial_working_day, business_hours, business_day_count, business_day_addition, business_day_search, calendar_composition, joint_calendar, exceptional_working_day.
Each listed module group has proposed mod.rs; source tree continues at conventions. No physical files admitted.

## Reconciliation candidates
Root owns generic exact temporal primitives, checked arithmetic, interval algebra, identity mechanisms and clock contracts. Calendar owns calendar-specific algorithms, interpretation, versioned zones, holidays and business day rules. Runtime owns operational scheduling. Avoid duplicate Gregorian algorithm, leap-year logic, interval algebra and clock implementation. Original root-to-Calendar migration dependency is not approved; ADR-003/R1 governs physical placement; no new graph edges. Jurisdiction references do not create a second jurisdiction authority. No consumer registration. Local resolution must distinguish unique, ambiguous and nonexistent; no silent choice. Working weeks supplied, not universally Saturday/Sunday. Candidate verification: 23/24/25-hour illustrative DST days, ambiguous and nonexistent local time, confirmed versus predicted observations, custom working week and joint calendars. No tests executed. Preserve existing canonical contracts and implementation gates. Owner approval and final signatures outstanding.


---

## Retained evidence: CALENDAR-ORIGINAL-RECOVERY-03.md

# Calendar original recovery 03 — B270

Source: rust/crates/common/calendar/CALENDAR-DESIGN.md; pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 94e7f702d5e14c2a68409efc01699015f4f31e11; characters 30001–45000 of 104705. Semantic digest, not verbatim recovery.

## Recovered architecture
- conventions/business_day: convention, unadjusted, following, modified_following, preceding, modified_preceding, nearest, custom. day_count: convention, year_fraction, actual_360, actual_365_fixed, actual_365_l, actual_actual_isda/icma/afb, thirty_360_us, thirty_e_360, thirty_e_360_isda, thirty_e_plus_360, business_252, no_leap, reference_period, custom. roll: end_of_month, day_of_month, weekday, imm, custom.
- fiscal: calendar, definition, year, quarter, period, week, boundary, transition, shortened/extended year; patterns calendar_year, offset_year, four_four_five, four_five_four, five_four_four, fifty_two_week, fifty_three_week, thirteen_period, custom; resolution period/year lookup, comparative period, boundary resolution.
- recurrence: rule, frequency, interval, anchor, termination, exception, inclusion, occurrence, iterator, expansion, filtering, validation. schedules: definition, request, generator, occurrence, version, period, frequency, anchor, forward/backward generation, adjustment, payment/fixing/settlement lag, duplicate dates; short/long initial/final stubs; ordering, coverage, consistency validation.
- market_calendars: market reference, trading/settlement days, sessions, boundaries, overnight sessions, early close, exceptional closure, cutoff, mapping. reporting: temporal window, as_of, rolling, period_to_date, comparative, bucket, partition. historical: date, reform, missing dates, era, timezone, holiday, resolution. temporal: effective period, publication/knowledge time, query, precision, partial date, uncertainty.
- parsing: date/time/datetime/instant/offset/duration/interval/recurrence, strict, ambiguous input. formatting: date/time/datetime/instant/duration/interval/fiscal period/format definition. localisation: locale reference, month/weekday/era names, date/time patterns, week preferences, numeral system, calendar preferences. standards: ISO8601, RFC3339/5545/9557, IANA tzdb, CLDR, financial conventions, version.
- registry: reader/builder/registration/lookup/query; indexes calendar/timezone/jurisdiction/holiday/temporal; snapshots manifest/comparison/retention; organisation/book/local overlays and resolution. validation: calendar/date/instant/timezone/holiday/business/fiscal/recurrence/schedule/registry/report. provenance: source/publication/authority/verification/licensing/history. integrity: canonical representation/digest/signature/manifest/verifier. interoperability: canonical schema/version/JSON/CSV/iCalendar/import/export. compatibility: legacy dates/clock/epoch seconds/period/timestamp/migration report. updates: package/manifest/change set/delta/staging/verification/activation/rollback/recovery. diagnostics: registry health, calendar/timezone/holiday coverage, clock quality, unresolved dates.
- data: arithmetic/observational/tabulated/historical/custom calendars; IANA releases/transitions/aliases and historical zones; leap seconds; regional/international/religious/historical holidays; national/regional/banking/settlement business calendars; government/commercial/retail fiscal calendars; securities/commodities/derivatives/settlement market calendars; conventions, localisation, reforms, standards, schemas, snapshots, manifests, licenses. Documentation includes architecture, contracts, decisions, temporal model, systems, zones, scales, business/financial/fiscal conventions, schedules, governance, security, migration, verification and per-file specifications. Tests cover all functional families plus completeness, concurrency, property, fuzz, offline, scale, integration and fixtures. Ten benchmarks: date/instant conversion, zone resolution, business-day count, day-count fraction, fiscal lookup, recurrence expansion, schedule generation, registry loading, concurrent readers.

## Recovered candidate contracts
EpochDay(i64); Instant {seconds:i128,nanoseconds:u32,time_scale:TimeScaleId}; ExactDuration {seconds:i128,nanoseconds:u32}; CivilDate {calendar:CalendarDefinitionId,year:i64,month:MonthIdentifier,day:u32}. Private fields and validated constructors. Exact dates and supported subsecond precision; higher precision extension or explicit error; rational year fractions; uncertainty separate; legacy floats isolated. No silent overflow, saturation or rounding. Identities: CalendarId, CalendarDefinitionId, TimeZoneId, TimeZoneDefinitionId, HolidayCalendarId, BusinessCalendarId, FiscalCalendarId, ConventionId, ScheduleDefinitionId, CalendarSnapshotId. CalendarSystem trait: definition_id(&self)->&CalendarDefinitionId; validate(&self,date:&CivilDate)->Result<(),CalendarError>; to_epoch_day(&self,date:&CivilDate)->Result<EpochDay,CalendarError>; from_epoch_day(&self,day:EpochDay)->Result<CivilDate,CalendarError>; days_in_month(&self,year:i64,month:&MonthIdentifier)->Result<u32,CalendarError>. Declare supported ranges, variants, guarantees and sources. Deterministic conversion preserves underlying day; retain original representation.

## Proposed reconciliation (not approved)
Reuse root exact temporal, interval, identifier, arithmetic and resource contracts. Normalize negative fractional durations explicitly; integer widths are candidate representation bounds, not arbitrary business caps. Calendar owns temporal convention fractions, not interest or discount amounts. Share recurrence/schedule frequency and anchor semantics; lazy expansion with explicit budgets. Fiscal boundaries do not close accounting periods. Market session definitions do not execute trades. Reporting windows do not calculate financial reports. Generic localisation belongs to Internationalisation; standard identity to Standards; jurisdiction identity to Jurisdiction. Registry overlays use generic scoped references, not book-specific hardcoding. Integrity delegates cryptographic primitives; updates produce validated candidate changes, external storage handles durable activation. No arbitrary executable definitions. Data-driven variants share algorithms. No new Cargo edges or package admission. Candidate signatures require collective review of resource budgets, uncertainty, precision and ownership.

Reference expectations (not executed Rust tests): 90/360=1/4; 90/365=18/73; 4-4-5 repeated four times gives 52 weeks/364 days; extra-week placement explicit. Preserve OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 G3 routes. All seven implementation gates remain open. Accounting and Ledger Core untouched. Next offset 45001.


---

## Retained evidence: CALENDAR-ORIGINAL-RECOVERY-04.md

# Calendar original recovery 04 — B271
Source: rust/crates/common/calendar/CALENDAR-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 94e7f702d5e14c2a68409efc01699015f4f31e11. Characters 45001–60000 of 104705; next offset 60001. Semantic digest, not verbatim recovery.

## Recovered requirements (sections 11–26 partial)
- Preserve original calendar representation; observational mappings confirmed, provisional or unresolved. Explicit month adjustment: clamp, carry, reject, preserve end of month. Distinguish elapsed duration from calendar arithmetic. Jan 31 + month clamp gives Feb 28 in 2026, Feb 29 in 2028; carry gives March 3 or March 2 respectively under excess-day convention.
- Complete approved IANA tzdb including available historical transitions and aliases; pin revision, never hardcode geographic offsets. Resolution unique, ambiguous, nonexistent, unknown definition, unsupported coverage. Explicit ambiguity policy.
- UTC, TAI, Unix/POSIX, GPS; versioned leap-second data; report lossy conversions, no invented future leap seconds.
- System, monotonic, fixed, simulated, external and recorded clocks. Original Clock::now(&self)->Result<ClockObservation,ClockError>; observation includes instant, source, precision, uncertainty. Clock reading not proof of occurrence. Proposed reconciliation: separate monotonic elapsed readings from civil instant contract; root owns generic clock semantics.
- Original TemporalContext { as_of: Instant, calendar_snapshot: CalendarSnapshotId, timezone: TimeZoneDefinitionId, fiscal_calendar: Option<FiscalCalendarId> }. No implicit wall clock in deterministic calculations. Proposed review: pin fiscal definition revision and applicable policies, avoid requiring irrelevant context for generic operations.
- Holidays: national, provincial, municipal, religious, banking, market, special declarations and exceptional closures. Fixed date, relative weekday, calendar-relative, lunar, substitution, one-off, partial closure, exceptional working day. Preserve jurisdiction, effective period, authority, original/observed date and confirmation status.
- Effective-dated working weeks, no universal weekend. Joint calendar all-open, any-open, primary, explicit validated combination; no arbitrary participant count, explicit resource budget. Missing coverage must not silently mean open or closed (proposed reconciliation).
- Business-day conventions unadjusted, following, modified following, preceding, modified preceding, nearest with explicit tie rule, declarative custom. Preserve original and adjusted date. Fixture Sunday 2027-01-31 with Sat/Sun closed and no holidays: following Feb 1, modified following and preceding Jan 29, unadjusted Jan 31.
- Day counts Actual/360, Actual/365 Fixed, Actual/365L, Actual/Actual ISDA/ICMA/AFB, 30/360 US, 30E/360, 30E/360 ISDA, 30E+/360, Business/252, No-Leap, custom. Calendar supplies fraction, Financial Mathematics supplies monetary calculation. Exact rational where possible; 90/360 vs 90/365. No blanket 365 divisor.
- Fiscal calendar supports Jan–Dec, Apr–Mar, Jul–Jun, Oct–Sep, arbitrary start, monthly/quarterly/weekly, thirteen periods, 4-4-5/4-5-4/5-4-4, 52/53 weeks, shortened/extended years, custom. Explicit anchoring, leap-week placement and comparative mapping. Accounting owns open/closed/locked/reopened decisions.
- Continuous reporting temporal boundaries: instant, second, minute, hour, day, week, month, quarter, fiscal/calendar year, rolling/custom historical, inception-to-date, comparative. Accounting/Ledger supply financial information and distinguish committed, estimates, incomplete accruals, unposted and unrecognized adjustments.
- Reporting windows (partial section 26): today, yesterday, week/month/quarter/year/fiscal-year to date, rolling 24 hours exact elapsed, rolling 30 days explicit calendar or elapsed semantics, previous equivalent period. Continue next offset.

## Disposition
Consumer-independent generic contracts; no reverse dependencies, no consumer registration. Root temporal primitives and Calendar specialist semantics remain proposed pending collective physical ownership and signature approval. No new Cargo edges or implementation admission. Preserve OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 G3 routes. Accounting and Ledger Core untouched. All seven implementation gates remain open. Examples are design vectors, not executed Rust tests.


---

## Retained evidence: CALENDAR-ORIGINAL-RECOVERY-05.md

# Calendar original recovery 05 — B272

Source: rust/crates/common/calendar/CALENDAR-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 94e7f702d5e14c2a68409efc01699015f4f31e11. Characters 60001–75000 of 104705. Semantic digest, not verbatim recovery.

## Recovered requirements
- Reporting date differs from generation instant; rolling 24 hours differs from local day. Prefer half-open [start,end) intervals; explicitly translate inclusive contractual endpoints preserving meaning. Shared boundary belongs only to following interval.
- Recurrence: subdaily, daily, weekly, monthly, quarterly, semiannual, annual, fiscal, custom (nine categories). Anchors, inclusions, exclusions, termination dates/counts, unbounded definitions; lazy iteration or bounded queries.
- Schedule applications: loans, mortgages, bonds, treasury bills, deposits, leases, insurance, pensions, payroll, depreciation, accruals, prepayments, subscriptions, tax deadlines, investment. Temporal dates only, not amounts or posting. Forward/backward generation, initial/final short/long stubs, irregular intervals, month-end, fixing/payment/settlement lags.
- Market calendars: trading days, local sessions, overnight and multiple sessions, early closes, independent settlement days, holidays, temporary closures, cutoffs, continuous markets. Scheduled operation is not observed operation; market identity and prices external.
- Settlement offsets T+0/T+1/T+2 and arbitrary validated offsets supplied by contract. Reference fixture Friday 2026-12-04, Saturday/Sunday closed, no holidays: T+0 Dec 4, T+1 Dec 7, T+2 Dec 8, T+3 Dec 9.
- Historical civil, proleptic, converted and uncertain dates distinct. Participating jurisdictions' 1582 reform moved from Oct 4 to Oct 15; not universal. Preserve assumptions and provenance.
- Partial dates: year, month, approximate, before, bounded range, unknown. Never silently substitute Jan 1 or midnight UTC.
- Standards/source targets: ISO 8601, RFC 3339, RFC 9557, RFC 5545, IANA TZDB, Unicode CLDR, BCP 47, ISDA, ICMA, national authorities, IERS. Pin editions, licensing, verification; no unverified conformance claims.
- Strict canonical versus localized parsing. 03/04/2026 ambiguous without context. Reject invalid leap days/months/offsets, nonfinite timestamps; explicit unknown calendar and unsupported precision; preserve partial historical dates. Formatting preserves canonical value. Display calendar independent of fiscal calendar and canonical representation.
- Jurisdiction owns identities/authorities; Calendar owns associated temporal rules (holidays, working weeks, zone associations, fiscal definitions, reforms, exceptions). Currency owns monetary identity; Units owns physical measurement; one elapsed-time conversion authority.
- Accounting owns recognition, accruals, prepayments, statements, closing/reopening, adjustments and policy; Calendar supplies boundaries/windows. Ledger owns authoritative transaction record, sequencing, balancing, hashes, reversals, durability, posting and concurrency. Equal timestamps possible; clock adjustment cannot reorder committed transactions.
- Temporal dimensions: occurrence, effective, recording, posting, settlement, value, due, maturity, valuation, reporting, knowledge, correction. Consumers assign business meaning.

## Proposed collective reconciliation
Reuse root interval algebra, exact temporal primitives, generic resource budgets and identifier mechanisms. Calendar owns calendar-specific rules; Internationalisation owns generic locale mechanisms; Standards owns standard identity. Generic schedule APIs must not hardcode consumers, market types, book types or tax obligations. No reverse dependencies, new Cargo edges, mandatory financial fields in generic values, or operational execution. Preserve original integration examples as migration evidence only. Distinguish source-derived requirements from proposed dispositions. Reference fixtures are design expectations, not executed Rust tests. Physical ownership, signatures, normative precedence and approval pending. OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 G3 routes unchanged; seven implementation gates open. Accounting and Ledger Core untouched.

Next offset 75001 (Taxation integration continuation).


---

## Retained evidence: CALENDAR-ORIGINAL-RECOVERY-06.md

# Batch 273 — Calendar original recovery 06
Source: rust/crates/common/calendar/CALENDAR-DESIGN.md; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 94e7f702d5e14c2a68409efc01699015f4f31e11; characters 75001–90000 of 104705. Semantic digest, not verbatim recovery. Next offset 90001.

## Recovered requirements
Tax deadlines use supplied rules; tax eligibility external. Security validity comparisons generic; authentication, signature enforcement, uncertainty policy and consensus external. Wall time is not causal order. Intelligence examples: invalid dates, ambiguity, sequence, passed deadlines, drift, fiscal mismatch, offset mismatch, stale coverage, duplicate occurrences, backward clocks. OCR text, confidence and evidence separate from canonical validity.
Registry layers: global baseline, timezone, holiday, business, fiscal, market, historical, organisation, book, local, federated. Private variants cannot overwrite public definitions. Generic scopes instead of consumer-specific registrations. Sources include IANA, Unicode, governments, gazettes, central banks, exchanges, settlement institutions, financial associations, archives. Preserve source, publication, effective period, knowledge time, revision, verification status, coverage, licensing, integrity evidence. Future unconfirmed dates provisional.
Offline validation, arithmetic, conversion, timezone, business days, holidays, fiscal resolution, schedules, day counts, history and local imports; remote acquisition optional. Explicit stale/missing data. Update stages: acquire authorized data, validate source/schema/licensing, reconcile identities, validate coverage/transitions, build immutable candidate, verify integrity/compatibility, activate via transactional storage, retain history/recovery. Never rewrite committed temporal evidence; authorized future recalculation preserves prior schedule.
Immutable definitions, pinned readers, atomic activation, lazy schedules, indexed/paginated history, indexed transitions/exceptions, bounded version-aware caching, resource-aware loading, checked ranges, bounded recurrence, verified recovery, external sync. No arbitrary cardinality caps; mathematical, standard, representation and resource bounds enforced.
Threats: forged definitions, malicious timezone updates, overflow, invalid input, infinite recurrence, resource exhaustion, historical tampering, scope contamination, clock manipulation, unauthorized changes, silent substitution, failed activation. Safe Rust; approved crypto and access control external.
Original 48 error variants: UnknownCalendar, UnknownCalendarDefinition, UnknownCalendarVariant, UnknownTimeZone, UnknownTimeScale, UnknownHolidayCalendar, UnknownBusinessCalendar, UnknownFiscalCalendar, UnknownConvention, InvalidDate, InvalidYear, InvalidMonth, InvalidDay, InvalidLeapDay, InvalidTime, InvalidInstant, InvalidOffset, InvalidDuration, InvalidInterval, InvalidEra, InvalidRecurrence, InvalidSchedule, InvalidFiscalPeriod, InvalidHolidayDefinition, InvalidCalendarDefinition, AmbiguousDate, AmbiguousLocalTime, NonexistentLocalTime, HistoricalDateUnavailable, UnsupportedDateRange, UnsupportedPrecision, PrecisionLoss, ArithmeticOverflow, ArithmeticUnderflow, MissingReferencePeriod, MissingCalendarData, UnconfirmedCalendarData, StaleCalendarData, ConflictingDefinitions, ClockUnavailable, ClockUncertainty, SnapshotNotFound, UnsupportedSchema, IntegrityFailure, SignatureVerificationFailure, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Reuse generic error authorities; no default epoch/current date.
Migration M1–M33: discovery, governance, primitives, acyclic graph, Gregorian migration, strict validation, checked arithmetic, exact timestamps, clock abstraction, compatibility, calendar conversion, additional systems, timezones, historical scales, holidays, business calendars, day counts, fiscal calendars, recurrence, schedules, market calendars, reporting windows, Accounting, Assets, Treasury, Taxation, Instruments, Jurisdiction, Ledger consumers, persistence/wire, authenticated updates, duplicate removal, independent verification. Consumer migration external; retain dates/clock facades until approved retirement; never silently reinterpret historical timestamps.
## Proposed dispositions
Generic namespace, clock, arithmetic, errors, integrity and resource contracts reused; Calendar owns temporal semantics and validated candidates, not persistent activation, networking or authorization. Package placement and signatures pending ADR-003/R1 and collective approval. No new graph edges or canonical contract edits. Accounting and Ledger Core untouched. Seven implementation gates remain open. No Rust tests executed.


---

## Retained evidence: CALENDAR-ORIGINAL-RECOVERY-07.md

# Calendar original recovery 07 — final acceptance reconciliation

Batch 274. Repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/calendar/CALENDAR-DESIGN.md, blob 94e7f702d5e14c2a68409efc01699015f4f31e11. Characters 90001–104705; next_offset null. All 63 sections inspected across batches 268–274. Semantic digest, not verbatim recovery.

## Source requirements
Nine book categories (Personal, Household, Community, Sole Trader, Company, Government, Financial Institution, International Organisation, future books) are examples only; adding books must not require rewriting Calendar. Basic recognition independent of monetisation.

13 invariants: date validity; reversible conversion where mapping permits; checked arithmetic; no silent instant precision loss; versioned zone rules; historical reproducibility; deterministic inputs and versions; explicit schedule ordering/collisions; no boundary duplication; fiscal definition correctness; offline computation; private scope isolation; no arbitrary code in untrusted definitions.

23 suites: Gregorian, alternative calendars, historical calendars, exact instants, arithmetic, time zones, daylight saving, time scales, clocks, holidays, business days, day counts, fiscal periods, recurrence, schedules, market calendars, reporting, compatibility, concurrency, recovery, fuzz, property, integration. Independent generic fixtures separate from external consumer tests.

14 regression expectations: reject 2026-02-30, 2026-02-29, Gregorian 1900-02-29, NaN, infinity, malformed clock and offset; accept 2024-02-29 and Gregorian 2000-02-29; extreme addition checked result/error; preserve valid pre-1970 instant; backward wall time not monotonic; preserve supported fractional precision; explicit ambiguous date resolution. No Rust tests executed.

Six 100% targets: approved IANA zones, baseline systems, holiday datasets, financial conventions, historical revisions, authoritative provenance. Ten zero targets: silent invalid dates, timestamp substitution, precision loss, unchecked arithmetic, unauthorized overwrites, duplicate date engines, duplicate financial calculation engines, duplicate Ledger Core, unsafe owned Rust, arbitrary calendar counts. Coverage against pinned approved datasets, not undocumented history.

19 file contract sections: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ALGORITHMS, TEMPORAL_SEMANTICS, PRECISION, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Reconcile AGENTS.md. No placeholders, empty modules or fabricated datasets.

## Original 37 criteria and proposed disposition
I = independent Common requirement; E = external migration/system evidence. No completion asserted.
- CAL-A01 [I] Governance reconciliation
- CAL-A02 [E] Temporal consumer audit
- CAL-A03 [I] Canonical exact temporal primitives
- CAL-A04 [I] Calendar identity contracts
- CAL-A05 [I] Strict date validation
- CAL-A06 [I] Checked arithmetic
- CAL-A07 [I] Calendar conversion
- CAL-A08 [I] Worldwide calendar systems
- CAL-A09 [I] Time-zone transitions
- CAL-A10 [I] Time scales and leap seconds
- CAL-A11 [I] Clock abstraction and uncertainty
- CAL-A12 [I] Worldwide holidays
- CAL-A13 [I] Business calendar composition
- CAL-A14 [I] Financial day-count conventions
- CAL-A15 [I] Fiscal definitions
- CAL-A16 [I] Recurrence
- CAL-A17 [I] Financial schedules
- CAL-A18 [I] Market calendars
- CAL-A19 [I] Continuous reporting windows
- CAL-A20 [I] Historical preservation
- CAL-A21 [I] Localisation and interoperability
- CAL-A22 [I] Provenance
- CAL-A23 [I] Dataset licensing
- CAL-A24 [I] Authenticated updates
- CAL-A25 [I] Offline and recovery
- CAL-A26 [I] Jurisdiction integration
- CAL-A27 [I] Currency and Units boundaries
- CAL-A28 [E] Financial Instruments integration
- CAL-A29 [E] Accounting integration
- CAL-A30 [E] Taxation integration
- CAL-A31 [E] Assets and Treasury integration
- CAL-A32 [I] Ledger Core non-duplication
- CAL-A33 [E] Legacy API migration
- CAL-A34 [E] Acyclic dependency verification
- CAL-A35 [I] Individual file specifications
- CAL-A36 [I] Verification specifications
- CAL-A37 [E] Independent D4 assessment

External legacy migration and workspace verification do not waive independent facade compatibility or acyclic Common boundary checks. Jurisdiction and Currency/Units reconciliation are internal semantic contracts, not new Cargo edges. Original separate vimbai_calendar package and six-specialist tree are historical proposals; retain vimbai_common pending ADR-003/R1. Original historical audit status (Calendar directory absent at original baseline, partial Accounting and governance inspection, datasets not acquired, D4 not achieved) is not a fresh audit of current repository. Root owns exact generic temporal primitives, checked arithmetic and clock contracts; Calendar owns specialist interpretation, schedules and day fractions; Internationalisation generic locale; Jurisdiction identities; Financial Mathematics monetary models; Runtime execution; Accounting recognition; Ledger Core recording invariants. Physical ownership, signatures, precedence and owner approval pending. No new dependency edges, no implementation admission, no changes to Accounting or Ledger Core. All seven implementation gates remain open. Next: Jurisdiction original design at pinned commit.


---

## Retained evidence: RECONCILIATION-WORKING.md

# Calendar — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Civil dates, business calendars and day-count conventions. Runtime clock and scheduling; Accounting periods.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-49 | Calendar | OVL-053, OVL-112 | LC-019, LC-021, LC-034, LC-044 | Own civil dates and versioned business calendars; Runtime supplies clock, Accounting periods. | Validate temporal evidence using canonical dates; no scheduler. | Invalid civil date refused; holiday revision cannot change historical effective date. |

## Acceptance counterexample

Reject invalid civil dates; preserve historical holiday editions.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-053 — Calendar

- Priority: P1 (provisional).
- Evidence: common/src/dates.rs: initial validation permits invalid civil dates.
- Proposed reconciliation and destination: Calendar canonical civil and business dates; Runtime clock; Accounting periods.
- Design rewrite keys: `common/calendar`, `accounting`, `runtime`.
- Future implementation acceptance: Reject invalid dates; version holidays and recurrence.
- Status: design pending; implementation deferred.


### OVL-057 — Internationalisation

- Priority: P2 (provisional).
- Evidence: Common design scope.
- Proposed reconciliation and destination: Internationalisation presentation; Currency and Calendar semantic values.
- Design rewrite keys: `common/internationalisation`, `common/currency`, `common/calendar`.
- Future implementation acceptance: Locale changes never alter authoritative values.
- Status: design pending; implementation deferred.


### OVL-068 — Cash forecast

- Priority: P0 (provisional).
- Evidence: Treasury cash_forecast.rs: ignored monthly/annual recurrence and incomplete runway.
- Proposed reconciliation and destination: Treasury forecast; Calendar recurrence; Financial Math/Statistics.
- Design rewrite keys: `treasury`, `common/calendar`, `common/financial_math`, `common/statistics`.
- Future implementation acceptance: All supported recurrences included; runway reflects net cash flows.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.


### OVL-112 — Calendar recurrence and execution identity

- Priority: P1 (provisional).
- Evidence: rust/apps/worker/src/lib.rs: due_at_of and repeat_of use f64; due_key formats fractional instants to six decimals; every_of documents month recurrence.
- Proposed reconciliation and destination: Common Calendar owns recurrence and exact instant representation; Automation defines business schedule and missed-run policy; Runtime computes due work through Calendar. Preserve historical run IDs through explicit migration.
- Design rewrite keys: `runtime`, `apps/worker`, `automation`, `common/calendar`.
- Future implementation acceptance: No collisions between distinct supported instants; explicit precision and timezone; month-end, leap-year, DST and missed-run tests; no silent skipped financial obligations.
- Status: design pending; implementation deferred.


### OVL-120 — Period policy and time representation

- Priority: P1 (provisional).
- Evidence: application/automation-hands/src/lib.rs: now f64, month/day derived by string slicing; period_of supports empty, last_month or named; depreciation checks length and hyphen. standard.rs uses first_of_next_month.
- Proposed reconciliation and destination: Calendar owns validated dates, recurrence and time zones; Accounting owns fiscal period and close policy; Books provides configuration; Runtime supplies trusted clock; Automation Hands resolves typed period references.
- Design rewrite keys: `application/automation-hands`, `accounting`, `common/calendar`, `platform/books`, `runtime`, `automation`.
- Future implementation acceptance: Invalid periods rejected; non-calendar fiscal periods and time zones supported; occurrence identity deterministic; no forced monthly closure for every Book type. Preserve existing defaults where applicable and approved.
- Status: design pending; implementation deferred.


### OVL-228 — Mandatory validated accounting date

- Priority: P0 (provisional).
- Evidence: Database src/lib.rs journal_month returns Option from entry_date and common dates::month_of; both create_family paths condition period check on Some(month). Upstream date validation not established.
- Proposed reconciliation and destination: Common Calendar owns date parsing; Accounting determines effective period; Database requires validated period identity for every financial commit. Refines OVL-214 and OVL-221.
- Design rewrite keys: `common/calendar`, `accounting`, `adapters/database`.
- Future implementation acceptance: Missing, invalid and boundary dates cannot bypass closed-period enforcement; concurrent closure tests.
- Status: design pending; implementation deferred.


### OVL-234 — Complete period history and valid effective dates

- Priority: P0 (provisional).
- Evidence: periods.rs closed_months and reopen_period list at most 4000 records; refusal_for returns Ok(None) when month_of fails. close_period compares month rather than exact end date and permits same-month closure.
- Proposed reconciliation and destination: Use indexed complete period queries and validated Calendar dates; Accounting explicitly defines permitted early closure policy, Database enforces committed period state. Refines OVL-228.
- Design rewrite keys: `accounting`, `adapters/database`, `common/calendar`.
- Future implementation acceptance: Invalid dates refused before posting; more than 4000 historical records cannot hide a closure; policy tests for same-month closure.
- Status: design pending; implementation deferred.


### OVL-243 — Prepayment schedule and release semantics

- Priority: P0 (provisional).
- Evidence: adapters/database/src/lib.rs: prepayment_release_receipt requires unique matching schedule share, exact positive movement, posted status, reference format and month-end date; apply_prepayment_release verifies schedule and rejects duplicate period in released and release_receipts arrays. Schedule verifier opening uses exact Money and unique period set; remaining body not reviewed. Pinned baseline.
- Proposed reconciliation and destination: Accounting owns schedule, allocation, release timing and history semantics; Common Calendar owns dates; Database atomically applies validated transition and enforces unique release identity. Do not infer that month-end-only policy supports all reporting requirements.
- Design rewrite keys: `accounting`, `common/calendar`, `adapters/database`, `application`.
- Future implementation acceptance: Exact allocation conservation, valid periods, partial reporting without forced close, concurrent release uniqueness, replay and historical policy version tests.
- Status: design pending; implementation deferred.


## Next qualification

Retrieve original design, reconcile every clause, qualify nested file ownership, dependencies, public types, migration and independent tests. No physical source inventory is approved.


## Batch 2 — foundational responsibility contracts

Proposed semantic module families, not approved physical paths or Cargo packages. Existing specialist designs must be recovered before replacement. Each row requires executable positive, negative and boundary tests.

| ID | Candidate module family | Contract | Acceptance counterexample |
|---|---|---|---|
| CA-01 | `civil/validation` | Validate calendar system, year/month/day and leap rules; explicit supported range or resource refusal, no fabricated dates. | 2025-02-29 refuses; 2024-02-29 accepts. |
| CA-02 | `business/editions` | Immutable versioned holiday and weekend definitions with jurisdiction and effective dates; no assumed universal weekend. | Holiday update cannot change historical calculation replay. |
| CA-03 | `business/adjustment` | Explicit following, preceding, modified conventions and bounded search with typed exhaustion. | Modified following crossing month selects preceding under declared convention. |
| CA-04 | `day_count/conventions` | Exact rational day-count fractions with named versioned convention, endpoint rules and schedule evidence. | Actual/365 fixed differs from Actual/Actual across leap year. |
| CA-05 | `temporal/zones` | Versioned timezone evidence and explicit ambiguity/nonexistence handling; no host-local default. Runtime supplies clock. | DST fold requires disambiguation; nonexistent local time refuses. |
| CA-06 | `intervals/boundaries` | Explicit inclusive/exclusive interval semantics and calendar identity; Accounting owns period eligibility, ledger owns recorded/effective evidence. | Adjacent half-open windows neither duplicate nor omit boundary events. |
| CA-07 | `compatibility/legacy` | Existing dates.rs facade delegates after validated migration; historical malformed dates quarantined, not silently corrected. | Invalid legacy date cannot become verified evidence. |


## Batch 2 — cross-component integration controls

- B2-01: Common root owns exact numerical operations and typed errors. Currency, Units and Calendar consume these primitives; no reverse specialist dependency in the root primitive layer. Semantic prerequisites do not approve Cargo edges.
- B2-02: Currency identity and settlement quantum are distinct from Money precision; ledger validates declared currency evidence and journal interchange, Banking approves rates and Accounting determines recognition.
- B2-03: Units supplies dimensional compatibility and conversion evidence; Commodities supplies reference identity, Catalogue commercial products and Inventory stock facts. No implicit conversion of quantity to money.
- B2-04: Calendar supplies versioned dates and day-count fractions; Runtime supplies clocks and scheduling; Accounting owns periods; ledger binds temporal evidence. Financial Mathematics and Actuarial consume declared conventions, never duplicate them.
- B2-05: Market Data owns observation semantics, not approved rates; Valuation consumes versioned currency, quantity and date evidence. No network fetch inside pure calculation.
- B2-06: Internationalisation formats values without changing canonical identity or precision. Jurisdiction and Standards supply versioned reference evidence, not executable accounting policy.
- B2-07: Preserve historical bytes, reject malformed new input, distinguish unknown evidence from zero. All migrations require consumer equivalence and independent verification.
- B2-08: No new ledger amendment identified by these proposed contracts. Existing six-decimal interchange and ADR packaging constraints remain controlling. No source execution or physical module approval.

## Batch 3 — collective reference controls

- B3-01: All four reference components use stable typed identities and immutable edition references. Common root owns generic identifiers, intervals, exact numbers and digest primitives; no duplicate primitive types.
- B3-02: Reference Data acquires, distributes and caches datasets; Common defines their semantic validation. Authenticity and trust decisions remain with authorized external owners. Offline missing or stale evidence is explicit, never fabricated.
- B3-03: Jurisdiction describes authority and adoption evidence; Standards describes framework editions; Taxation, Compliance and Accounting decide applicability and recognition. No statutory defaults or executable policy engine in Common.
- B3-04: Classification maps reference concepts; Accounting owns account classification and chart decisions. A crosswalk is evidence, not an authorization to reclassify committed entries.
- B3-05: Internationalisation is a presentation and explicit input-parsing boundary; canonical serialization and ledger commitment are locale-independent. Currency and Calendar retain semantic authority.
- B3-06: Reference editions may be superseded, never destructively rewritten. Effective time and recorded time remain distinct. Historical lookup requires the originally bound edition or explicit unavailable evidence.
- B3-07: Semantic prerequisites do not approve Cargo dependencies. Root primitives cannot depend on specialist modules; shared reference contracts must not create mutual imports.
- B3-08: All tests below are proposed acceptance obligations, not executed results. No ledger amendment is proposed; XO-48, XO-50, XO-51, XO-59 boundaries must be checked against the retained ledger register. Original specialist documents remain missing; no replacement approval.


## Batch 4 — collective economic semantics controls

- B4-01: Commodity identity, instrument identity, agreement revision and occurrence identity are distinct typed references. Common root owns generic identity primitives; no duplicate Money or Quantity representation.
- B4-02: Commodities owns grades and reference specifications; Catalogue owns commercial products, Inventory owns stock, Logistics owns delivery execution and Costing owns cost assignment.
- B4-03: Financial Instruments owns typed instrument terms; Contracts owns generic agreement terms. Instrument-specific terms reference agreement revisions without duplicating generic obligations or introducing reciprocal dependencies.
- B4-04: Domain Contracts owns lifecycle and enforceability workflows; Investment owns holdings; Accounting owns classification, recognition and measurement policy. Common structural validation is not a business approval.
- B4-05: Economic Events represents occurrences, not transport messages or journal entries. Platform Events owns delivery; Application orchestrates; ledger-core owns operation equivalence and commitment evidence.
- B4-06: Market Data observations and Valuation results reference immutable terms, grade, currency, quantity and calendar editions. No network acquisition, pricing engine or implicit currency conversion in these four components.
- B4-07: Preserve exact decimals and rational quantities, distinguish unknown from zero, retain historical evidence and explicit uncertainty. Six-decimal journal interchange remains a separate existing boundary.
- B4-08: Proposed module families and semantic prerequisites are not approved Cargo edges or physical files. No ledger amendment is identified by this batch; original specialist recovery, indirect master screening and executable qualification remain pending.


## Collective reconciliation — batch 5 mathematical integration

- **MC-25 — Single numerical owner:** Common root owns generic arithmetic and transcendental algorithms; specialists delegate. No competing decimal type.
- **MC-26 — Approximation evidence:** Every approximate result records method/version, input digest, precision, enclosure or justified error estimate, and convergence status. Estimates are not certified bounds.
- **MC-27 — Resource and failure:** Caller supplies resource budget; deterministic work accounting; exhausted budget returns incomplete outcome, never success or zero.
- **MC-28 — Monetary boundary:** Quantise only under explicit policy; preserve currency and residual; existing six-decimal journal interchange remains until approved amendment.
- **MC-29 — Model ownership:** Common owns reusable primitives; Calculations owns approved specialist measurement; domains own facts and decisions; Accounting recognition; ledger-core commitment.
- **MC-30 — Historical reproducibility:** Pin data, assumptions, calendar, method and precision versions; no implicit current time or network; historical evidence remains immutable.
- **MC-31 — Independent tests:** Use exact rational reference cases, independently derived bounds, metamorphic properties and adversarial cases; no float oracle for authoritative results.
- **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.

All contracts are proposed design obligations, not executable evidence. Original specialist designs remain unavailable; recover and reconcile before replacement. Remaining 240 indirect master findings are not qualified by this batch.

Consumer boundary: use versioned mathematical results only where applicable; do not implement competing algorithms or infer business authority from a mathematical result. No new dependency is implied.


## Collective reconciliation batch 6 — Market and valuation foundations

### Collective integration controls

- **MC-33 — Observation versus approval:** Market Data records evidence; Banking approves posting rates; Currency converts. Reject market quote substituted for approval.
- **MC-34 — Historical knowledge:** Separate effective and knowledge times; pin editions. Replay must exclude later revisions.
- **MC-35 — Single mathematical engine:** Valuation delegates generic numerical, probability and discount algorithms; no duplicate production pricing model pending ownership approval.
- **MC-36 — Measurement versus recognition:** Valuation returns evidence, Accounting selects recognition and ledger-core validates committed effects. No direct journal writer.
- **MC-37 — Precision and uncertainty:** No floats; distinguish numerical enclosure from model uncertainty; explicit quantisation with refusal on unresolved rounding.
- **MC-38 — Offline evidence:** Pure selection and measurement consume supplied snapshots; Integrations and Reference Data own transport; missing evidence is typed failure.
- **MC-39 — Resource and determinism:** Explicit budgets and stable ordering; exhaustion cannot produce certified result; no hardcoded business capacity.
- **MC-40 — Qualification:** Independent vectors, historical replay and consumer migration required; no implied Cargo package approval or D4 claim.

All module paths below are semantic candidates, not verified physical files. Original specialist designs remain missing; 240 indirect master findings remain pending. No repository rescan, code changes or ledger amendments. XO-52 and XO-53 remain controlling ledger interfaces.

Consumer boundary: preserve supplied observation and valuation evidence references when applicable; do not introduce market ingestion, valuation arithmetic or posting authority into this component. Existing component ownership remains unchanged.


## Collective reconciliation batch 7 — Indirect master findings, tranche 1

40 of 240 indirect findings individually assessed. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-002 — Payroll and HR

- Common interfaces: units, calendar, common.
- Proposed obligation: Represent leave quantities and dated remuneration inputs without implicit unit conversion.
- External ownership and acceptance: HR owns enrolment and leave; Payroll owns valuation; test hours versus days with explicit conversion evidence.
- Original master acceptance: One enrolment and leave authority; monetary payroll consumes verified facts.

#### OVL-003 — Tax obligations

- Common interfaces: currency, calendar, jurisdiction, common.
- Proposed obligation: Supply dated currency and jurisdiction references and exact amounts for statutory versus posted reconciliation.
- External ownership and acceptance: Taxation owns obligations; Accounting owns recognition; test reversal and effective-date mismatch without netting away differences.
- Original master acceptance: Reconcile statutory and posted balances with effective dates, reversals and provenance.

#### OVL-012 — Bank reconciliation

- Common interfaces: common, currency, calendar.
- Proposed obligation: Supply exact comparison and explicit tolerance primitives with dated currency context.
- External ownership and acceptance: Bank reconciliation owns matching; test tolerance does not authorize cross-currency equality.
- Original master acceptance: One matching authority, explicit tolerances, complete scoped data and historical migration.

#### OVL-027 — NPO volunteers

- Common interfaces: common, calendar.
- Proposed obligation: Provide opaque volunteer reference and dated service facts.
- External ownership and acceptance: HR/NPO own identity and service history; test Common stores no volunteer register.
- Original master acceptance: Single volunteer identity and service history.

#### OVL-031 — Budget profit and loss

- Common interfaces: common, financial_math, calendar.
- Proposed obligation: Represent dated scenarios and exact assumptions separately from observed facts.
- External ownership and acceptance: Budgeting owns forecasts; test scenario cannot be presented as actual.
- Original master acceptance: Actuals and forecasts clearly separated; applicable tax assumptions explicit.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-061 — Group tax

- Common interfaces: jurisdiction, calendar, standards.
- Proposed obligation: Supply dated jurisdiction and legislation references.
- External ownership and acceptance: Taxation owns determination; test different effective editions without duplicate tax computation.
- Original master acceptance: One tax determination with jurisdiction and effective dates.

#### OVL-065 — Foreign operation translation

- Common interfaces: currency, calendar, common.
- Proposed obligation: Supply dated rate evidence and exact conversion primitives.
- External ownership and acceptance: Group Accounting owns translation; test rate orientation and preserve translation versus remeasurement distinction.
- Original master acceptance: Distinguish remeasurement from translation; complete CTA reconciliation.

#### OVL-071 — Interim reporting

- Common interfaces: calendar, standards, common.
- Proposed obligation: Supply arbitrary date intervals and exact aggregation.
- External ownership and acceptance: Accounting and Reporting own interim facts; test partial periods without invented comparatives.
- Original master acceptance: Any period from actual records; no fabricated comparatives or fixed tax assumptions.

#### OVL-078 — R&D tax credit

- Common interfaces: jurisdiction, calendar, standards.
- Proposed obligation: Supply effective legislation and date references.
- External ownership and acceptance: Taxation owns eligibility; test R&D tax credit distinct from credit risk.
- Original master acceptance: Effective jurisdiction and legislation; not confused with credit risk.

#### OVL-085 — Ageing duplication

- Common interfaces: calendar, common.
- Proposed obligation: Supply interval boundary and exact amount primitives.
- External ownership and acceptance: Payables and Receivables own ageing; test boundary dates belong to exactly one bucket.
- Original master acceptance: No overlapping buckets; reconcile total overdue amounts.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-118 — Depreciation and period-close ordering

- Common interfaces: calendar, common.
- Proposed obligation: Provide effective dates, intervals and exact amounts.
- External ownership and acceptance: Accounting and Automation own depreciation ordering; test late facts without changing historical dates.
- Original master acceptance: Concurrent and restarted execution cannot close prematurely or duplicate depreciation; late entries follow authorised reopening or adjustment policy; reporting remains continuously available. Actual scheduler ordering unverified.

#### OVL-137 — Worker liveness and distributed execution

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked durations and occurrence identity.
- External ownership and acceptance: Runtime owns leases and recovery; elapsed time cannot prove exclusive execution.
- Original master acceptance: Stalled worker detected; restart and overlapping workers cannot duplicate financial effects; missed occurrences recover under explicit policy.

#### OVL-153 — Revenue recognition evidence and allocation

- Common interfaces: contracts, common, calendar.
- Proposed obligation: Provide agreement revisions, exact allocation and independent date values.
- External ownership and acceptance: Accounting owns revenue recognition; test residual conservation and zero denominator refusal.
- Original master acceptance: Preserve exact allocation; validate progress and denominators; reconcile residual allocation and cumulative versus incremental recognition; verify contract modifications, satisfaction evidence and independent billing dates before posting.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-166 — Period state and commit isolation

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact interval and revision comparisons.
- External ownership and acceptance: Accounting and Database own period eligibility and isolation; date comparison alone cannot authorize posting.
- Original master acceptance: Race closing, reopening and posting, including backdated entries; every outcome corresponds to an authorised serial order.

#### OVL-191 — Canonical accounting specification and continuous report contract

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact aggregation and arbitrary as-of intervals.
- External ownership and acceptance: Accounting owns reports; distinguish pending facts from committed revision.
- Original master acceptance: Report arbitrary as-of dates from one committed revision; pending operations excluded or explicitly labelled; no duplicate normative design.

#### OVL-201 — Autonomous reporting and pending financial effects

- Common interfaces: common, calendar, economic_events.
- Proposed obligation: Provide effective dates, exact amounts and occurrence references.
- External ownership and acceptance: Accounting owns continuous reporting; provisional effects must remain distinguishable.
- Original master acceptance: Reports before close are correct at a stated revision; missing policy refuses posting; provisional figures disclose pending effects.

#### OVL-202 — Executable automation and default rule ownership

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked due dates and operation identifiers.
- External ownership and acceptance: Automation owns scheduling and execution; identity alone cannot prove completion.
- Original master acceptance: Initialisation is idempotent; due actions are authorised and traceable; no duplicate posting; closing cannot precede required work.

#### OVL-203 — Book-owned measure definitions and source vocabulary

- Common interfaces: common, statistics, calendar.
- Proposed obligation: Provide exact ratios, aggregation and explicit intervals.
- External ownership and acceptance: Books owns measure definitions; undefined denominator must not become zero.
- Original master acceptance: Editable measures use canonical sources, explicit windows and visible errors; no hidden hardcoded industry branch or silent zero.

#### OVL-214 — Account and period precondition commitment

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked revision and date comparisons.
- External ownership and acceptance: Accounting, ledger-core and Database own preconditions; stale context must be revalidated before retry.
- Original master acceptance: Race account changes and period close against posting; no stale-policy commitment; retry revalidates.


Remaining indirect findings: 80. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 11 — Indirect master findings, tranche 5

200 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-221 — Transactional predecessor and period enforcement

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked predecessor references and interval comparisons.
- External ownership and acceptance: Database owns coordination; stale date or head evidence cannot authorize append.
- Original master acceptance: Concurrent close versus append, separate connections, independent Books and stale predecessor tests; verify all period mutations share coordination.

#### OVL-233 — Period reopening semantic transition

- Common interfaces: common, calendar.
- Proposed obligation: Represent dated intervals and revision references without lifecycle policy.
- External ownership and acceptance: Accounting owns reopening and Database coordination; actor reference alone is not authorization.
- Original master acceptance: Concurrent close/reopen/append tests, stale reopen refusal and durable actor/reason evidence.

#### OVL-238 — Depreciation register transition and replay

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact amounts, period references and checked revisions.
- External ownership and acceptance: Assets and Database own depreciation transition; changed snapshot must not be equivalent.
- Original master acceptance: Concurrent and repeated depreciation requests produce one effect per authorised recognition identity; changed snapshot refuses.

#### OVL-240 — Prepayment release policy versus persistence

- Common interfaces: common, calendar, financial_math.
- Proposed obligation: Provide exact schedule fractions and explicit quantisation.
- External ownership and acceptance: Accounting owns release policy; Database owns atomic uniqueness and stale policy refusal.
- Original master acceptance: Exact scheduled release, duplicate refusal, changed policy and concurrent release parity across both backends.

#### OVL-250 — Automation depreciation completion evidence

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact charge amounts and asset-period references.
- External ownership and acceptance: Application requires durable financial evidence; successful calculation is not commitment.
- Original master acceptance: Trace downstream calls; demonstrate each completed asset-period has exactly one committed journal effect, including interruption and resume.

#### OVL-253 — Atomic depreciation lifecycle

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact depreciation amounts and dated occurrence references.
- External ownership and acceptance: Accounting and Database own atomic effects or explicit pending state; no false completion.
- Original master acceptance: Inject failure between writes; no double charge or false completion; receipt links journal and register.

#### OVL-254 — Depreciation uniqueness and complete enumeration

- Common interfaces: common, calendar.
- Proposed obligation: Provide scoped asset-period identity and checked cursor primitives.
- External ownership and acceptance: Database owns uniqueness and Assets complete enumeration; no fixed record cap.
- Original master acceptance: Test more than 1000 assets and charges, concurrent duplicate attempts and restart.

#### OVL-258 — Metadata ordering and protected namespaces

- Common interfaces: common, calendar.
- Proposed obligation: Provide deterministic version and timestamp comparison primitives.
- External ownership and acceptance: Offline Sync owns nonfinancial merge; never apply last-write-wins to financial history.
- Original master acceptance: Out-of-order and equal-time concurrent writes converge; protected namespaces cannot be changed by generic metadata operations.


Remaining indirect findings: 40. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 12 — Indirect master findings, tranche 6

240 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-284 — PostgreSQL active connection admission

- Common interfaces: common, calendar.
- Proposed obligation: Checked durations and resource counts.
- External ownership and acceptance: Database and Runtime own admission and cancellation; no unbounded thread growth.
- Original master acceptance: Concurrent load respects configured active limit, deadlines and cancellation; no unbounded thread growth.

#### OVL-285 — Monotonic database ordering

- Common interfaces: common, calendar.
- Proposed obligation: Separate wall-clock observations from monotonic ordering keys.
- External ownership and acceptance: Database owns cursor order and sync sequence; equal or regressed clocks cannot lose rows.
- Original master acceptance: Equal timestamps and clock regression do not skip or duplicate cursor results; sync sequence independently verified.

#### OVL-292 — Membership departure and audit atomicity

- Common interfaces: common, calendar.
- Proposed obligation: Versioned revocation evidence references and temporal comparison.
- External ownership and acceptance: Tenancy and Offline Sync own authority policy; Database commits audit evidence atomically.
- Original master acceptance: Crash between transition and evidence cannot lose audit; stale device cannot commit after revocation under defined offline policy.


Remaining indirect findings: 0. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Batch 13 — Collective ownership and duplication elimination

Proposed controlling allocation for the retained working designs, not a source-level duplication audit. Consumer names denote semantic use, not Cargo dependencies. Root must not import specialist packages under R1; opaque references or caller-supplied evidence avoid reverse dependencies. Existing APIs and historical requirements remain until migration is verified. No original specialist design is replaced.

| Contract | Authority | Consumers | Responsibility | Nonduplication boundary | Required counterexample |
|---|---|---|---|---|---|
| CO-06 | calendar | jurisdiction standards contracts financial_math actuarial market_data | Civil dates, intervals and day-count | Other components supply effective dates and convention references, not duplicate date engines. | Leap-day and adjacent half-open intervals preserve exact day counts. |
| CO-10 | internationalisation | currency calendar classification | Locale presentation and parsing | Canonical encoding stays in root; labels never replace identity. | Changing locale cannot change canonical amount bytes. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-03 | root | units calendar financial_math | Fraction implementations | numeric/fractions | Preserve exact numerator and denominator; reject zero denominator. | One third multiplied by three equals one exactly. |
| DA-14 | calendar | financial_math actuarial | Day-count algorithms | day_count/conventions | Financial Math supplies convention selection, not calendar implementation. | Compare leap-year Actual/Actual and 30/360 fixtures. |
| DA-15 | calendar | jurisdiction standards contracts market_data | Date interval predicates | intervals/boundaries | Each specialist owns meaning of effective interval. | Adjacent half-open intervals never overlap. |
| DA-16 | calendar | internationalisation market_data | Timezone resolution | temporal/zones | Presentation remains Internationalisation; observed instant stays immutable. | Ambiguous local time requires explicit resolution. |
| DA-20 | internationalisation | currency calendar classification | Locale formatting | locale/identity | Canonical root encoding never uses locale. | Locale change leaves digest input unchanged. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/calendar/business/adjustment.rs` | CA-03 — Explicit following, preceding, modified conventions and bounded search with typed exhaustion. |
| `src/calendar/business/editions.rs` | CA-02 — Immutable versioned holiday and weekend definitions with jurisdiction and effective dates; no assumed universal weekend. |
| `src/calendar/business/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/civil/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/civil/validation.rs` | CA-01 — Validate calendar system, year/month/day and leap rules; explicit supported range or resource refusal, no fabricated dates. |
| `src/calendar/compatibility/legacy.rs` | CA-07 — Existing dates.rs facade delegates after validated migration; historical malformed dates quarantined, not silently corrected. |
| `src/calendar/compatibility/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/day_count/conventions.rs` | CA-04 — Exact rational day-count fractions with named versioned convention, endpoint rules and schedule evidence. |
| `src/calendar/day_count/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/intervals/boundaries.rs` | CA-06 — Explicit inclusive/exclusive interval semantics and calendar identity; Accounting owns period eligibility, ledger owns recorded/effective evidence. |
| `src/calendar/intervals/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/temporal/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/temporal/zones.rs` | CA-05 — Versioned timezone evidence and explicit ambiguity/nonexistence handling; no host-local default. Runtime supplies clock. |
| `test_vectors/calendar/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/calendar/contracts.rs` | Positive, negative and boundary cases for CA-01, CA-02, CA-03, CA-04, CA-05, CA-06, CA-07. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Specify calendar editions, day count, ambiguous local time and interval endpoints. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/calendar/TEMPORAL-CONVENTIONS.md`
- `src/calendar/business/adjustment.rs`
- `src/calendar/business/editions.rs`
- `src/calendar/business/mod.rs`
- `src/calendar/civil/mod.rs`
- `src/calendar/civil/validation.rs`
- `src/calendar/compatibility/legacy.rs`
- `src/calendar/compatibility/mod.rs`
- `src/calendar/day_count/conventions.rs`
- `src/calendar/day_count/mod.rs`
- `src/calendar/intervals/boundaries.rs`
- `src/calendar/intervals/mod.rs`
- `src/calendar/mod.rs`
- `src/calendar/temporal/mod.rs`
- `src/calendar/temporal/zones.rs`
- `test_vectors/calendar/vectors.json`
- `tests/calendar/contracts.rs`


## Batch 21 — individual specialist source contracts

### FC-179 — `src/calendar/business/adjustment.rs`

- **Responsibility:** Business-day convention application
- **Inputs:** Date, edition, convention, search budget
- **Outputs:** Adjusted date and evidence
- **Invariant:** Modified following respects original month
- **Failure:** No eligible date within budget
- **Semantic prerequisite:** calendar/business/editions.rs; calendar/civil/validation.rs
- **Acceptance:** Month-end holiday with next business day next month uses preceding under modified following

### FC-180 — `src/calendar/business/editions.rs`

- **Responsibility:** Versioned business calendar definition
- **Inputs:** Calendar ID, jurisdiction reference, holidays, weekend rules, validity
- **Outputs:** Immutable edition
- **Invariant:** No universal weekend assumption
- **Failure:** Conflicting rules or missing coverage
- **Semantic prerequisite:** primitives/identifiers; temporal
- **Acceptance:** Friday can be nonworking in one edition and working in another

### FC-181 — `src/calendar/business/mod.rs`

- **Responsibility:** Declare and curate calendar/business module
- **Inputs:** Qualified child declarations: src/calendar/business/adjustment.rs, src/calendar/business/editions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/adjustment.rs; src/calendar/business/editions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-182 — `src/calendar/civil/mod.rs`

- **Responsibility:** Declare and curate calendar/civil module
- **Inputs:** Qualified child declarations: src/calendar/civil/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/civil/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-183 — `src/calendar/civil/validation.rs`

- **Responsibility:** Calendar-specific civil date validation
- **Inputs:** Calendar system and year/month/day
- **Outputs:** Validated date
- **Invariant:** Apply explicit calendar leap rules
- **Failure:** Invalid date or unsupported system
- **Semantic prerequisite:** temporal/civil_date.rs
- **Acceptance:** Gregorian 1900-02-29 fails; 2000-02-29 succeeds

### FC-184 — `src/calendar/compatibility/legacy.rs`

- **Responsibility:** Legacy date facade
- **Inputs:** Historical date text and explicit convention
- **Outputs:** Validated date or preserved failure
- **Invariant:** No silent repair
- **Failure:** Malformed or ambiguous date
- **Semantic prerequisite:** calendar/civil/validation.rs; temporal/parsing.rs
- **Acceptance:** 2025-02-30 rejected without rewriting input

### FC-185 — `src/calendar/compatibility/mod.rs`

- **Responsibility:** Declare and curate calendar/compatibility module
- **Inputs:** Qualified child declarations: src/calendar/compatibility/legacy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/compatibility/legacy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-186 — `src/calendar/day_count/conventions.rs`

- **Responsibility:** Exact day-count convention
- **Inputs:** Dates, convention edition, schedule evidence
- **Outputs:** Rational year fraction
- **Invariant:** Endpoint and denominator rules explicit
- **Failure:** Missing schedule or invalid ordering
- **Semantic prerequisite:** calendar/civil/validation.rs; numeric/fractions
- **Acceptance:** ACT/365F for one day returns 1/365

### FC-187 — `src/calendar/day_count/mod.rs`

- **Responsibility:** Declare and curate calendar/day_count module
- **Inputs:** Qualified child declarations: src/calendar/day_count/conventions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/day_count/conventions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-188 — `src/calendar/intervals/boundaries.rs`

- **Responsibility:** Calendar-aware interval boundaries
- **Inputs:** Validated endpoints and inclusion policy
- **Outputs:** Interval or intersection
- **Invariant:** Delegate generic interval predicates; no period closure authority
- **Failure:** Inverted endpoints or incompatible calendars
- **Semantic prerequisite:** temporal/interval.rs; calendar/civil/validation.rs
- **Acceptance:** Adjacent half-open intervals share no day

### FC-189 — `src/calendar/intervals/mod.rs`

- **Responsibility:** Declare and curate calendar/intervals module
- **Inputs:** Qualified child declarations: src/calendar/intervals/boundaries.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/intervals/boundaries.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-190 — `src/calendar/mod.rs`

- **Responsibility:** Declare and curate calendar module
- **Inputs:** Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/mod.rs; src/calendar/civil/mod.rs; src/calendar/compatibility/mod.rs; src/calendar/day_count/mod.rs; src/calendar/intervals/mod.rs; src/calendar/temporal/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-191 — `src/calendar/temporal/mod.rs`

- **Responsibility:** Declare and curate calendar/temporal module
- **Inputs:** Qualified child declarations: src/calendar/temporal/zones.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/temporal/zones.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-192 — `src/calendar/temporal/zones.rs`

- **Responsibility:** Versioned local time resolution
- **Inputs:** Local time, zone ID, rules edition, disambiguation
- **Outputs:** Instant or ambiguity/nonexistence result
- **Invariant:** No host-local default
- **Failure:** Gap, overlap without choice, missing rules
- **Semantic prerequisite:** temporal/instant.rs; temporal/offset.rs
- **Acceptance:** DST overlap requires explicit choice


## Batch 26 — Supporting file contracts

### FC-455 — `specifications/calendar/TEMPORAL-CONVENTIONS.md`

- **Responsibility:** Maintain normative design for TEMPORAL-CONVENTIONS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 1900 leap day rejects; ACT/365F one day equals 1/365

### FC-456 — `test_vectors/calendar/vectors.json`

- **Responsibility:** Portable independent oracle dataset for calendar
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 1900 leap day rejects; ACT/365F one day equals 1/365

### FC-457 — `tests/calendar/contracts.rs`

- **Responsibility:** Execute calendar positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 1900 leap day rejects; ACT/365F one day equals 1/365


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `calendar` has 17 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 38 — Source reconciliation

Batch 38: SRC-008 requires real calendar validation, not string shape; see ../assurance/SOURCE-RECONCILIATION.md.

## Batch 39 source obligations

- SRC-013: Calendar: validated civil dates, checked arithmetic, typed integer instants; explicit offset semantics. Acceptance: Reject 2026-02-30, NaN and infinity; extreme offsets return typed error; leap-year roundtrip.
- SRC-014: Runtime supplies explicit clock evidence; pure Common receives typed instant; monotonic elapsed time distinct from wall time. Acceptance: Injected pre-epoch, rollback, equal timestamps and unavailable clock; replay independent of live time.
See `../assurance/SOURCE-RECONCILIATION.md` for evidence.


## Batch 43 — original design evidence

## calendar

Original: [CALENDAR-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/common/calendar/CALENDAR-DESIGN.md); blob `94e7f702d5e14c2a68409efc01699015f4f31e11`; retrieved text length 104705 characters.

Proposed contract: Separate civil date, instant, duration, calendar period and business calendar. Pin calendar and time-zone revisions; explicit ambiguity and gap policies. Runtime supplies clock evidence; pure calendar does not read wall time. Checked arithmetic and typed parse errors.

Acceptance vectors (not executed): Reject February 30 and nonfinite instants; leap-year century cases; offset validation; DST gap/fold; overflow; holiday revision; offline replay.

Migration: retain legacy public interfaces as adapters until consumer inventory and conformance pass; do not create a competing authority. Full original requirement mapping and approval remain pending.



## Batch 48 supplement
See `specifications/calendar/TEMPORAL-REPLAY-CONTRACT.md` for proposed interface, failure and replay requirements. Clock acquisition belongs to runtime; accounting owns fiscal policy; calendar owns date computation.


## Batch 79 — Calendar closure

Original and dates.rs retrieved at pinned commit; relevant opening sections reviewed. See assurance/CALENDAR-ORIGINAL-CLOSURE-REVIEW.md for nine proposed dispositions and temporal vectors.


---

## Retained evidence: TEMPORAL-CONVENTIONS.md

# Temporal conventions

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Civil dates bind a calendar system and validated fields; instants, offsets and durations use Common temporal primitives. Calendar supplies versioned interpretation, not a second instant representation. Gregorian leap rules distinguish century years divisible by 400. Other systems require explicit supported definitions. Invalid dates are rejected, never normalized silently.

Business calendar editions bind jurisdiction reference, weekend and holiday rules, validity and provenance. Following and preceding search in the specified direction; modified following uses preceding if following crosses the original month. Search uses explicit resource budgets and returns exhaustion rather than a fabricated date. No universal weekend or holiday assumption. Historical editions remain immutable and offline-resolvable.

Day-count returns exact rational fractions under named versioned conventions. ACT/365F uses actual elapsed days divided by 365; schedule-dependent conventions require schedule evidence. Endpoint semantics and treatment of reversed intervals must be explicit per convention. Generic interval predicates remain in Common temporal; half-open [a,b) and [b,c) do not overlap. Accounting owns reporting periods and eligibility; no calendar operation closes a ledger period.

Local time resolution requires zone identity and rules edition. A gap yields nonexistent time; overlap yields ambiguity unless explicit choice is supplied. Never use host-local defaults or wall-clock observations as ledger sequence evidence. Runtime supplies clocks, ledger-core owns authoritative temporal commitments.

Conformance: Gregorian 1900 and 2000 leap cases, one-day ACT/365F = 1/365, modified following at month end, differing weekend editions, adjacent intervals, DST gap and overlap, missing zone edition and exhausted business-day search. Historical inputs and selected rules must reproduce results without network access.


## Batch 67 — Reference lifecycle reconciliation

Holiday and timezone editions are pinned independently; revised calendars cannot rewrite prior results.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


---

## Retained evidence: TEMPORAL-REPLAY-CONTRACT.md

# Temporal Replay Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/calendar/CALENDAR-DESIGN.md` blob `94e7f702d5e14c2a68409efc01699015f4f31e11`. Opening section inspected only; full comparison pending.

## Ownership
Clock acquisition belongs to runtime; accounting owns fiscal policy; calendar owns date computation.

## Interface
Input: Instant or local date, calendar, zone edition, business-day convention.
Output: Resolved date or instant with edition and ambiguity resolution.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Reject ambiguous local time without explicit fold policy; missing holiday coverage is not a working day assumption. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test DST gaps/folds, leap dates, holiday revisions and replay using pinned editions. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the calendar reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.


## Batch 53 — Foundational integrity

FI-03 and FI-04 require explicit clock failure, exact instants, strict civil date validation and checked arithmetic; FI-07 requires replay without host clock.


## Batch 66 — Temporal and historical qualification

TC-01/06/09/10 require exact instants, explicit time scale and zone edition, half-open intervals, separate knowledge cutoff and typed missing evidence. Reject invalid civil dates; replay must not read host time.


## Batch 70 — concurrency reconciliation

CD-07 separates wall, monotonic and logical time; clock failure cannot substitute epoch. Capture event time for replay.

See `assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md` for acceptance and evidence.


## Canonical Calendar extracts — SIGNATURE-RECONCILIATION
Source `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md` SHA-256 `60f3b6658319bb63ab697c0c7d2e6928eb9c9e107ef1ea0a6fd889f42ecafff3`. Retained extracts are subordinate to canonical registers.

## FC-179 — `src/calendar/business/adjustment.rs`

```rust
pub fn adjust_business_day(date: &CivilDate, rule: &AdjustmentRule, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<CivilDate, CalendarError>;
```

Bound search by budget; missing calendar coverage fails. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-180 — `src/calendar/business/editions.rs`

```rust
pub fn select_calendar(id: &CalendarId, cutoff: &ReferenceCutoff, snapshot: &CalendarSnapshot) -> Result<CalendarEdition, CalendarError>;
```

Separate effective and knowledge cutoffs. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-181 — `src/calendar/business/mod.rs`

Assembly only. Registered direct children: `src/calendar/business/adjustment.rs`, `src/calendar/business/editions.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-182 — `src/calendar/civil/mod.rs`

Assembly only. Registered direct children: `src/calendar/civil/validation.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-183 — `src/calendar/civil/validation.rs`

```rust
pub fn validate_date(parts: &DateParts, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;
```

Reject impossible dates, including invalid leap days. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-184 — `src/calendar/compatibility/legacy.rs`

```rust
pub fn adapt_legacy_date(text: &str, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;
```

No malformed-to-zero coercion. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-185 — `src/calendar/compatibility/mod.rs`

Assembly only. Registered direct children: `src/calendar/compatibility/legacy.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-186 — `src/calendar/day_count/conventions.rs`

```rust
pub fn year_fraction(interval: &DateInterval, convention: &DayCountConvention, budget: &mut WorkBudget) -> Result<Rational, CalendarError>;
```

Explicit endpoint and convention; no universal 365-day basis. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-187 — `src/calendar/day_count/mod.rs`

Assembly only. Registered direct children: `src/calendar/day_count/conventions.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-188 — `src/calendar/intervals/boundaries.rs`

```rust
pub fn validate_interval(start: &CivilDate, end: &CivilDate) -> Result<DateInterval, CalendarError>;
```

Half-open interval proposal; reject reversed endpoints. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-189 — `src/calendar/intervals/mod.rs`

Assembly only. Registered direct children: `src/calendar/intervals/boundaries.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-190 — `src/calendar/mod.rs`

Assembly only. Registered direct children: `src/calendar/business/mod.rs`, `src/calendar/civil/mod.rs`, `src/calendar/compatibility/mod.rs`, `src/calendar/day_count/mod.rs`, `src/calendar/intervals/mod.rs`, `src/calendar/temporal/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-191 — `src/calendar/temporal/mod.rs`

Assembly only. Registered direct children: `src/calendar/temporal/zones.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-192 — `src/calendar/temporal/zones.rs`

```rust
pub fn resolve_local(local: &LocalDateTime, zone: &ZoneEdition) -> Result<LocalResolution, CalendarError>;
```

Represent gaps and overlaps explicitly; no silent DST choice. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.


## Canonical Calendar extracts — IMPLEMENTATION-WORK-PACKAGES
Source `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` SHA-256 `c8b627686d0cfd409d39ff3c61a105b787f237a41159c1a57f2ba9871b2ce695`. Retained extracts are subordinate to canonical registers.

## FC-179 — `src/calendar/business/adjustment.rs`

- **Responsibility:** Business-day convention application
- **Inputs:** Date, edition, convention, search budget
- **Outputs:** Adjusted date and evidence
- **Invariant:** Modified following respects original month
- **Failure:** No eligible date within budget
- **Semantic prerequisite:** calendar/business/editions.rs; calendar/civil/validation.rs
- **Acceptance:** Month-end holiday with next business day next month uses preceding under modified following

**Inherited interface:**

```rust
pub fn adjust_business_day(date: &CivilDate, rule: &AdjustmentRule, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<CivilDate, CalendarError>;
```

Bound search by budget; missing calendar coverage fails. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Bound search by budget; missing calendar coverage fails. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-179 | `src/calendar/business/adjustment.rs` | 4 | 9 | FC-180, FC-183 |  | Month-end holiday with next business day next month uses preceding under modified following |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-180 — `src/calendar/business/editions.rs`

- **Responsibility:** Versioned business calendar definition
- **Inputs:** Calendar ID, jurisdiction reference, holidays, weekend rules, validity
- **Outputs:** Immutable edition
- **Invariant:** No universal weekend assumption
- **Failure:** Conflicting rules or missing coverage
- **Semantic prerequisite:** primitives/identifiers; temporal
- **Acceptance:** Friday can be nonworking in one edition and working in another

**Inherited interface:**

```rust
pub fn select_calendar(id: &CalendarId, cutoff: &ReferenceCutoff, snapshot: &CalendarSnapshot) -> Result<CalendarEdition, CalendarError>;
```

Separate effective and knowledge cutoffs. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Separate effective and knowledge cutoffs. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-180 | `src/calendar/business/editions.rs` | 1 | 8 |  | FC-135, FC-142 | Friday can be nonworking in one edition and working in another |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-181 — `src/calendar/business/mod.rs`

- **Responsibility:** Declare and curate calendar/business module
- **Inputs:** Qualified child declarations: src/calendar/business/adjustment.rs, src/calendar/business/editions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/adjustment.rs; src/calendar/business/editions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/business/adjustment.rs`, `src/calendar/business/editions.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/business/adjustment.rs, src/calendar/business/editions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-181 | `src/calendar/business/mod.rs` | 5 | 10 | FC-179, FC-180 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-182 — `src/calendar/civil/mod.rs`

- **Responsibility:** Declare and curate calendar/civil module
- **Inputs:** Qualified child declarations: src/calendar/civil/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/civil/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/civil/validation.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/civil/validation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-182 | `src/calendar/civil/mod.rs` | 4 | 4 | FC-183 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-183 — `src/calendar/civil/validation.rs`

- **Responsibility:** Calendar-specific civil date validation
- **Inputs:** Calendar system and year/month/day
- **Outputs:** Validated date
- **Invariant:** Apply explicit calendar leap rules
- **Failure:** Invalid date or unsupported system
- **Semantic prerequisite:** temporal/civil_date.rs
- **Acceptance:** Gregorian 1900-02-29 fails; 2000-02-29 succeeds

**Inherited interface:**

```rust
pub fn validate_date(parts: &DateParts, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;
```

Reject impossible dates, including invalid leap days. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Reject impossible dates, including invalid leap days. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-183 | `src/calendar/civil/validation.rs` | 3 | 3 | FC-075 |  | Gregorian 1900-02-29 fails; 2000-02-29 succeeds |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-184 — `src/calendar/compatibility/legacy.rs`

- **Responsibility:** Legacy date facade
- **Inputs:** Historical date text and explicit convention
- **Outputs:** Validated date or preserved failure
- **Invariant:** No silent repair
- **Failure:** Malformed or ambiguous date
- **Semantic prerequisite:** calendar/civil/validation.rs; temporal/parsing.rs
- **Acceptance:** 2025-02-30 rejected without rewriting input

**Inherited interface:**

```rust
pub fn adapt_legacy_date(text: &str, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;
```

No malformed-to-zero coercion. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** No malformed-to-zero coercion. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-184 | `src/calendar/compatibility/legacy.rs` | 4 | 4 | FC-080, FC-183 |  | 2025-02-30 rejected without rewriting input |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-185 — `src/calendar/compatibility/mod.rs`

- **Responsibility:** Declare and curate calendar/compatibility module
- **Inputs:** Qualified child declarations: src/calendar/compatibility/legacy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/compatibility/legacy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/compatibility/legacy.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/compatibility/legacy.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-185 | `src/calendar/compatibility/mod.rs` | 5 | 5 | FC-184 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-186 — `src/calendar/day_count/conventions.rs`

- **Responsibility:** Exact day-count convention
- **Inputs:** Dates, convention edition, schedule evidence
- **Outputs:** Rational year fraction
- **Invariant:** Endpoint and denominator rules explicit
- **Failure:** Missing schedule or invalid ordering
- **Semantic prerequisite:** calendar/civil/validation.rs; numeric/fractions
- **Acceptance:** ACT/365F for one day returns 1/365

**Inherited interface:**

```rust
pub fn year_fraction(interval: &DateInterval, convention: &DayCountConvention, budget: &mut WorkBudget) -> Result<Rational, CalendarError>;
```

Explicit endpoint and convention; no universal 365-day basis. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Explicit endpoint and convention; no universal 365-day basis. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-186 | `src/calendar/day_count/conventions.rs` | 4 | 6 | FC-183 | FC-130 | ACT/365F for one day returns 1/365 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-187 — `src/calendar/day_count/mod.rs`

- **Responsibility:** Declare and curate calendar/day_count module
- **Inputs:** Qualified child declarations: src/calendar/day_count/conventions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/day_count/conventions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/day_count/conventions.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/day_count/conventions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-187 | `src/calendar/day_count/mod.rs` | 5 | 7 | FC-186 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-188 — `src/calendar/intervals/boundaries.rs`

- **Responsibility:** Calendar-aware interval boundaries
- **Inputs:** Validated endpoints and inclusion policy
- **Outputs:** Interval or intersection
- **Invariant:** Delegate generic interval predicates; no period closure authority
- **Failure:** Inverted endpoints or incompatible calendars
- **Semantic prerequisite:** temporal/interval.rs; calendar/civil/validation.rs
- **Acceptance:** Adjacent half-open intervals share no day

**Inherited interface:**

```rust
pub fn validate_interval(start: &CivilDate, end: &CivilDate) -> Result<DateInterval, CalendarError>;
```

Half-open interval proposal; reject reversed endpoints. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Half-open interval proposal; reject reversed endpoints. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-188 | `src/calendar/intervals/boundaries.rs` | 5 | 5 | FC-079, FC-183 |  | Adjacent half-open intervals share no day |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-189 — `src/calendar/intervals/mod.rs`

- **Responsibility:** Declare and curate calendar/intervals module
- **Inputs:** Qualified child declarations: src/calendar/intervals/boundaries.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/intervals/boundaries.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/intervals/boundaries.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/intervals/boundaries.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-189 | `src/calendar/intervals/mod.rs` | 6 | 6 | FC-188 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-190 — `src/calendar/mod.rs`

- **Responsibility:** Declare and curate calendar module
- **Inputs:** Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/mod.rs; src/calendar/civil/mod.rs; src/calendar/compatibility/mod.rs; src/calendar/day_count/mod.rs; src/calendar/intervals/mod.rs; src/calendar/temporal/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/business/mod.rs`, `src/calendar/civil/mod.rs`, `src/calendar/compatibility/mod.rs`, `src/calendar/day_count/mod.rs`, `src/calendar/intervals/mod.rs`, `src/calendar/temporal/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-190 | `src/calendar/mod.rs` | 7 | 11 | FC-181, FC-182, FC-185, FC-187, FC-189, FC-191 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-191 — `src/calendar/temporal/mod.rs`

- **Responsibility:** Declare and curate calendar/temporal module
- **Inputs:** Qualified child declarations: src/calendar/temporal/zones.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/temporal/zones.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/temporal/zones.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/temporal/zones.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-191 | `src/calendar/temporal/mod.rs` | 4 | 4 | FC-192 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-192 — `src/calendar/temporal/zones.rs`

- **Responsibility:** Versioned local time resolution
- **Inputs:** Local time, zone ID, rules edition, disambiguation
- **Outputs:** Instant or ambiguity/nonexistence result
- **Invariant:** No host-local default
- **Failure:** Gap, overlap without choice, missing rules
- **Semantic prerequisite:** temporal/instant.rs; temporal/offset.rs
- **Acceptance:** DST overlap requires explicit choice

**Inherited interface:**

```rust
pub fn resolve_local(local: &LocalDateTime, zone: &ZoneEdition) -> Result<LocalResolution, CalendarError>;
```

Represent gaps and overlaps explicitly; no silent DST choice. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Represent gaps and overlaps explicitly; no silent DST choice. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-192 | `src/calendar/temporal/zones.rs` | 3 | 3 | FC-076, FC-078 |  | DST overlap requires explicit choice |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

