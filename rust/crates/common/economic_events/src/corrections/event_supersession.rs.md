## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `corrections/duplicate_resolution.rs`; the rest waits for a user that needs it.

<!-- Immutable prior-event supersession; planned design only, no implementation claimed. -->

# Ownership

This file owns binding a qualified successor to exact original fact revision.

# Does not own

This file does not own mutating historical evidence or completing another action.

# Invariants

New edition links one original predecessor and retains its independent visibility cutoff. Reusing original operation returns existing association only.

# Integration

~~~text
Qualified correction receipt and exact predecessor
   ↓
Immutable prior-event supersession
   ↓
Historical event resolver
~~~

# Scalability

Walk sparse scoped predecessor chains with bounded cuts.

# Determinism

Pin lineage and ordered recording times.

# Resource safety

Reject inconsistent source refs without exposing protected content.

# Errors

MissingPredecessor, ScopeMismatch and SupersessionConflict differ.

# Serialization

Store predecessor/successor IDs, scopes and effective/recorded times.

# Testing

**Proposed; NotRun.** After correcting six to five, t1 keeps six while later t2 sees five, without new cumulative effect.
