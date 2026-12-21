<!-- Retrieve measure at authorized basis cut; planned design only, no implementation claimed. -->

# Ownership

This file owns retrieve measure at authorized basis cut for AssetId, carrying basis and cutoff.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No use of value as retirement or disposal proof

# Integration

~~~text
Scoped AssetId, carrying basis and cutoff
   ↓
Retrieve measure at authorized basis cut
   ↓
Authorized carrying amount query review
~~~

# Scalability

Page scoped carrying amount query under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous carrying amount query unchanged.

# Serialization

Versioned scope, AssetId, carrying basis and cutoff, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** At residual read amount 100 with separate active state.
