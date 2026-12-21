# Ownership

This file owns the descriptive design of failed conformance result semantics. Its exact architecture anchor is `contracts/CONTRACTS-DESIGN.md` line 2280 (`failed.md`), with pinned owner evidence at `contracts/CONTRACTS-DESIGN.md`. It is a documentary clarification, not an executable workflow, authority, policy approval, or implementation.

# Does not own

This file does not own repository permissions, legal or compliance determinations, live deployments, policy enforcement, credentials, protected information, or mutations. Authoritative component contracts and actual independently attributed verification remain distinct.

# Invariants

- Failed describes a reported unmet criterion and cannot be hidden by missing evidence or aggregated passes.
- Missing evidence cannot silently become a pass or grant.
- This document cannot create a second authoritative owner.

# Integration

```text
synthetic owner-attributed failed conformance result semantics description
    ↓
this documentary reference contract
    ↓
design verification reviewer
```

This is a conceptual description, not instructions for operational execution.

# Scalability

No semantic limit is imposed on failed-result records. Physical evidence retention and runtime capacity are outside this documentary scope.

# Determinism

Equal declared input editions, scope and evidence references preserve the same meaning regardless of presentation order. Changes in scope or attribution are visible rather than merged by names.

# Resource safety

Use invented, non-personal examples only. No actual policy changes, repository configuration, service operation, secrets, logs or private records are required to review this description.

# Errors

Unattributed, mismatched or absent evidence remains specifically unresolved, Blocked, Failed or NotRun as applicable; it cannot be relabeled Pass. Do not infer an approval or authoritative decision.

# Serialization

Illustrative documentary fields: Profile edition, requirement ref, evidence ref and reported Failed. This is not a new executable schema or wire format.

# Testing

Proposed case `META139-941` — NotRun: Mock profile C1 reports Q1 Passed and Q2 Failed. The failed required Q2 stays visible instead of being called complete. This acceptance case evaluates the documentary distinction only; no runtime behavior is asserted.
