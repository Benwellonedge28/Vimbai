> **Built 2026-12-26.** What the code does, its rules and its tests are on [the folder page](mod.rs.md). The rest of this page is the earlier design and
> asks for more than is built.

<!-- Payroll cutoff input snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze evidence-qualified hours for each run.

# Does not own

This file does not own approving HR attendance or paying workers.

# Invariants

Eight scheduled and seven approved yields seven in original; later approved one does not alter snapshot.

# Integration

~~~text
HR approved time proofs at exact cutoff
   ↓
Payroll cutoff input snapshot
   ↓
Payroll calculation setup
~~~

# Scalability

Stream eligible worker rows under frozen cut.

# Determinism

Stable worker/assignment IDs and exact units.

# Resource safety

Do not load late hours into historical run.

# Errors

CutMismatch and InputEvidenceMissing.

# Serialization

Store exact original input hashes/refs and approval edition.

# Testing

**Proposed; NotRun.** Seven frozen; later one only separate request.
