<!-- Freeze service credit rule edition; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze service credit rule edition for MemberCut, RuleVersion and observed intervals.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Rule revision creates own cut and does not rewrite old service basis

# Integration

~~~text
Scoped MemberCut, RuleVersion and observed intervals
   ↓
Freeze service credit rule edition
   ↓
Authorized rule version view
~~~

# Scalability

Read scoped rule version by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding rule version state.

# Serialization

Versioned scope, MemberCut, RuleVersion and observed intervals, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Overlap from correction remains retained pending approval.
