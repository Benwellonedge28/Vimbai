<!-- Immutable supersession edge; planned design only, no implementation claimed. -->

# Ownership

This file owns linking exact predecessor and successor editions.

# Does not own

This file does not own delivery or rewriting original artifact.

# Invariants

Supersession attaches new lineage without relabeling original receipts.

# Integration

~~~text
Qualified lifecycle transition
   ↓
Immutable supersession edge
   ↓
Issued document reader
~~~

# Scalability

Traverse scoped edge pages.

# Determinism

Pin transition identity and both revisions.

# Resource safety

Do not load or expose unauthorized predecessor bytes.

# Errors

MissingApproval and AmbiguousSuccessor differ.

# Serialization

Record predecessor, successor, reason and qualified receipt ref.

# Testing

**Proposed; NotRun.** Lose R2 acknowledgement; original transition resolves while R1 remains addressable.
