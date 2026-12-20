<!-- Reconstruct eligibility at original recorded cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruct eligibility at original recorded cutoff for RecordedCut and owner version graph.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Backdated correction yields successor view only

# Integration

~~~text
Scoped RecordedCut and owner version graph
   ↓
Reconstruct eligibility at original recorded cutoff
   ↓
Authorized historical reconstruction view
~~~

# Scalability

Use bounded pages and a scoped historical reconstruction index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original historical reconstruction unchanged.

# Serialization

Versioned scope, RecordedCut and owner version graph, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Earlier period remains exact after later effective-date change.
