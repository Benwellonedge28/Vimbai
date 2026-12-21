<!-- Point-in-time adoption history preserves independent dates; planned design only, no implementation claimed. -->

# Ownership

This file owns selection of qualified historical adoption evidence.

# Does not own

This file does not own deciding legal applicability or Accounting recognition.

# Invariants

Publication, adoption, effective and recorded time are separate. Later correction does not rewrite issued historical evidence.

# Integration

~~~text
Versioned adoption evidence and explicit cutoffs
   ↓
Point-in-time adoption history preserves independent dates
   ↓
Historical standards readers
~~~

# Scalability

Index and page versioned records.

# Determinism

Match effective and recorded cut separately against pinned edition.

# Resource safety

Check scope before reading evidence.

# Errors

MissingEvidence, Conflict, NotYetEffective.

# Serialization

Scoped edition and separate dates with original references.

# Testing

**Proposed; NotRun.** Published June, adopted July, effective August does not change as-reported effective edition in July.
