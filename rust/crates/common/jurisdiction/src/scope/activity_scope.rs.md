## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `ContextKind` in `context/jurisdiction_context.rs`.

<!-- Purpose-bound territory scope; planned design only, no implementation claimed. -->

# Ownership

This file owns territory candidate sets for an explicit activity role.

# Does not own

This file does not own legal determination or residence verification.

# Invariants

Never collapse employment, residency and selling into one actor location

# Integration

~~~text
Scoped activity facts
   ↓
Purpose-bound territory scope
   ↓
Jurisdiction resolver
~~~

# Scalability

Page only requested role results

# Determinism

Freeze facts, role and edition

# Resource safety

Do not disclose data from other roles

# Errors

MissingRole differs from empty candidates

# Serialization

Named activity role and scoped territory refs

# Testing

**Proposed; NotRun.** Working in A, residing in B and selling in C produce separate results; missing role is rejected.
