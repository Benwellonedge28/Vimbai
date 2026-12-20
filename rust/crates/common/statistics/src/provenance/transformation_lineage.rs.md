<!-- Transformation and training-split lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns binding immutable preparation inputs, fitted parameters and split qualification to downstream observations.

# Does not own

This file does not own fitting on unauthorized data or authoring source observations.

# Invariants

Data transformation records original scope and split evidence. Replay cannot silently substitute newer processing or training data.

# Integration

~~~text
Approved transformation and scoped original dataset
   ↓
Transformation and training-split lineage
   ↓
Reproduction and audit
~~~

# Scalability

Traverse versioned references in bounded pages.

# Determinism

Pin exact dataset, split and policy editions.

# Resource safety

Do not leak restricted source observations through descriptors.

# Errors

MissingSplit, EvidenceMismatch and InaccessibleSource differ.

# Serialization

Store original data ref, transformation edition and training split manifest.

# Testing

**Proposed; NotRun.** Reuse original split to reproduce valid transformed sample; altered or unavailable split blocks proof.
