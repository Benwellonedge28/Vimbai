<!-- Contracts payment schedule reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `schedules::payment_schedule_reference` Contracts boundary. Implement it at `src/schedules/payment_schedule_reference.rs` after the corresponding qualified gates are available.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Separate planned payment, due obligation, verified settlement and posted journal. A scheduled deadline or sent request is not proof of delivered or legally served notice

# Integration

~~~text
approved dated clauses and governing calendars
   ↓
Contracts payment schedule reference contract
   ↓
Contracts deadline and notice views
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors

# Errors

Distinguish CalendarUnavailable / NoticeUnknown. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent

# Serialization

Use a versioned typed representation with `schedule_id, operative_revision, calendar_version, recurrence_id`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Across an approved calendar exception, send a notice but obtain no delivery evidence; mark delivery unknown. Incomplete covenant inputs leave compliance unresolved, not a pass. Exercise the archived payment schedule reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
