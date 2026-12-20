<!-- Keep report totals subordinate to evidence links; planned design only, no implementation claimed. -->

# Ownership

This file owns keep report totals subordinate to evidence links from RiskCut and exact treatment receipt refs.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Reject comparisons with swapped scoped evidence even if aggregates match

# Integration

~~~text
Scoped RiskCut and exact treatment receipt refs
   ↓
Keep report totals subordinate to evidence links
   ↓
Risk audit
~~~

# Scalability

Page scoped risk treatment report records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by risk audit.

# Errors

UnqualifiedEvidence keeps the original risk treatment report state unchanged.

# Serialization

Versioned scope, RiskCut and exact treatment receipt refs, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Replay reports original treatment receipt with no second record.
