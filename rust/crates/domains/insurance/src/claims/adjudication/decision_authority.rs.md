<!-- Qualify claim reviewer; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify claim reviewer from DecisionScope and GrantVersion.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Role authorizes only exact policy and decision type

# Integration

~~~text
Scoped DecisionScope and GrantVersion
   ↓
Qualify claim reviewer
   ↓
Decision registry
~~~

# Scalability

Page scoped decision authority records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by decision registry.

# Errors

UnqualifiedEvidence keeps the original decision authority state unchanged.

# Serialization

Versioned scope, DecisionScope and GrantVersion, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Wrong policy scope refuses approval even with same amount.
