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
