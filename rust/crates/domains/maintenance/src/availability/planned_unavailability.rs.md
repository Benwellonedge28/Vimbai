<!-- Maintenance planned unavailability contract; planned design only, no implementation claimed. -->

# Ownership

This file owns planned unavailability in the Maintenance `availability` namespace. It is the implementation contract for planned `src/availability/planned_unavailability.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

# Does not own

This file does not own scheduling, equipment release or the interpretation of legal service coverage. It does not change the baseline adapter, consumer or stored records; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Classify downtime against an approved planned window and stop counting at restored evidence; schedule alone is not downtime. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence

# Integration

~~~text
approved service calendar and reviewed interval evidence
   ↓
Maintenance planned unavailability contract
   ↓
asset availability projection
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by normalized interval start, end, state precedence and stable evidence ID rather than arrival order. Conflicting versions require explicit selection or rejection

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success

# Serialization

Use a versioned representation carrying calendar revision, half-open start/end, service state, coverage and cutoff. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Partial and unknown availability. Require the service window [08:00,18:00). Accept available [08:00,11:00), planned outage [11:00,13:00), overlapping unplanned outage [12:00,14:00), and restricted [14:00,17:00). Configure outage precedence as unplanned over planned: expect 3 h full, 1 h planned, 2 h unplanned, 3 h restricted and 1 h unknown. Count no overlap twice; full availability alone is 3/10. Empty required service yields NotApplicable. Check the planned unavailability boundary against the named owner proof.
