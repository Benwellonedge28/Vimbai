<!-- Local financial snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns Local financial snapshot read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

For local financial snapshot, preserve original record and event IDs, cutoff and last durable state. Resume within scope; late facts create newer revisions rather than rewriting frozen historical views.

# Integration

~~~text
Qualified model basis, exact source assumptions and owner evidence
   ↓
Local financial snapshot
   ↓
Authorized scoped evidence consumers, advisory planning and independent review
~~~

# Scalability

Read pinned, scoped ranges with stable ordered keys; bound resources, expose partial coverage and retain cut in continuation.

# Determinism

Identify exact original subject, owner, typed Money/units, observation role, effective and recorded cuts, and rule edition.

# Resource safety

Safe Rust only, with checked arithmetic and resource budgets; no credential handling or effects from read paths.

# Errors

ScopeMismatch, EvidenceIncomplete, UnsupportedEdition, or SourceRevisionConflict.

# Serialization

Serialize original scoped IDs, source cut and independent status roles; absence, explicit zero and unknown differ.

# Testing

**Proposed; NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. Additional module case: Local financial snapshot: Advance the current revision after recording the original outcome and resolve by original identity. Expected: For local financial snapshot, preserve original record and event IDs, cutoff and last durable state. Resume within scope; late facts create newer revisions rather than rewriting frozen historical views. No independently authoritative financial effect is emitted.
