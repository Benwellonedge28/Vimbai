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
