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
