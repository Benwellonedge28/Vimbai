<!-- Src Availability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `availability_context.rs`, `availability_estimate.rs`, `availability_target.rs`, `available_time.rs`, `operational_time.rs`, `planned_unavailability.rs`, `required_service_time.rs`, `restricted_availability.rs`, `unavailable_time.rs`, `unplanned_unavailability.rs`, `verification.rs`. The pinned owner design declares `src/availability/mod.rs` at line 980.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `availability_context.rs`, `availability_estimate.rs`, `availability_target.rs`, `available_time.rs`, `operational_time.rs`, `planned_unavailability.rs`, `required_service_time.rs`, `restricted_availability.rs`, `unavailable_time.rs`, `unplanned_unavailability.rs`, `verification.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Verify the declared composition of these previously qualified child contracts: `availability_context.rs`, `availability_estimate.rs`, `availability_target.rs`, `available_time.rs`, `operational_time.rs`, `planned_unavailability.rs`, `required_service_time.rs`, `restricted_availability.rs`, `unavailable_time.rs`, `unplanned_unavailability.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved service calendar and reviewed interval evidence
   ↓
Src Availability interface composition
   ↓
asset availability projection
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by normalized interval start, end, state precedence and stable evidence ID rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying calendar revision, half-open start/end, service state, coverage and cutoff. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** Partial and unknown availability. Require the service window [08:00,18:00). Accept available [08:00,11:00), planned outage [11:00,13:00), overlapping unplanned outage [12:00,14:00), and restricted [14:00,17:00). Configure outage precedence as unplanned over planned: expect 3 h full, 1 h planned, 2 h unplanned, 3 h restricted and 1 h unknown. Count no overlap twice; full availability alone is 3/10. Empty required service yields NotApplicable. For this module, compare closure over `availability_context.rs`, `availability_estimate.rs`, `availability_target.rs`, `available_time.rs`, `operational_time.rs`, `planned_unavailability.rs`, `required_service_time.rs`, `restricted_availability.rs`, `unavailable_time.rs`, `unplanned_unavailability.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
