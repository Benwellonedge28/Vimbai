> **Built 2026-12-26.** What the code does, its rules and its tests are on [the folder page](mod.rs.md). The rest of this page is the earlier design and
> asks for more than is built.

<!-- Worker per-assignment result provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve result detail by exact input ID.

# Does not own

This file does not own netting away assignment scope errors.

# Invariants

W1/A1 source approval cannot produce W1/A2 result even if total unchanged.

# Integration

~~~text
Worker result snapshot and exact authorized HR input refs
   ↓
Worker per-assignment result provenance
   ↓
Payrun review projection
~~~

# Scalability

Page distinct worker/assignment entries.

# Determinism

Pin source version and worker identity separately.

# Resource safety

Do not merge duplicate name/amount rows.

# Errors

AssignmentMismatch.

# Serialization

Retain stable worker, assignment and original approval refs.

# Testing

**Proposed; NotRun.** A2 substitution fails result qualification.
