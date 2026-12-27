# timezones/ambiguous_time.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `Twice` or `Never` of `Local` in `timezones/local_resolution.rs`.

<!-- Explicit fold disambiguation; planned design only, no implementation claimed. -->

# Ownership

This file owns representing repeated local-time candidates and the exact chosen fold policy.

# Does not own

This file does not own creating offset rules or inferring user preference.

# Invariants

Reject remains unresolved for both candidates. Earlier and Later are separate explicit policies; no arrival-order selection.

# Integration

~~~text
Qualified fold candidates and supplied disambiguation
   ↓
Explicit fold disambiguation
   ↓
Instant conversion
~~~

# Scalability

Evaluate bounded candidate set per request.

# Determinism

Use exact instant order and policy edition.

# Resource safety

Withhold unsupported zoned result if candidate evidence is incomplete.

# Errors

AmbiguousTime and PolicyUnavailable differ.

# Serialization

Store source wall time, both sorted instants and selected policy.

# Testing

**Proposed; NotRun.** For October fixture, reject yields Ambiguous; Earlier yields first and Later second.
