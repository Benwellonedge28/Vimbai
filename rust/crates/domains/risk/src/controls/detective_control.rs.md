<!-- Keep detective signal separate from resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns keep detective signal separate from resolution for SignalEvidence, control basis and decision owner.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Detection cannot impose penalty, infer misconduct or treatment

# Integration

~~~text
Scoped SignalEvidence, control basis and decision owner
   ↓
Keep detective signal separate from resolution
   ↓
Authorized detective control review
~~~

# Scalability

Index scoped detective control at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original detective control state unchanged.

# Serialization

Versioned scope, SignalEvidence, control basis and decision owner, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Reviewed indicator remains open.
