# Ownership

This file owns the descriptive design of service and capability distinction. Its exact architecture anchor is `catalog/CATALOG-DESIGN.md` line 2815 (`SERVICE-VS-CAPABILITY.md`), with pinned owner evidence at `catalog/services/accounting.yaml`. It is a documentary clarification, not an executable workflow, authority, policy approval, or implementation.

# Does not own

This file does not own repository permissions, legal or compliance determinations, live deployments, policy enforcement, credentials, protected information, or mutations. Authoritative component contracts and actual independently attributed verification remain distinct.

# Invariants

- A capability descriptor is not a service instance and a service name does not establish that a capability is delivered.
- Missing evidence cannot silently become a pass or grant.
- This document cannot create a second authoritative owner.

# Integration

```text
synthetic owner-attributed service and capability distinction description
    ↓
this documentary reference contract
    ↓
design verification reviewer
```

This is a conceptual description, not instructions for operational execution.

# Scalability

No semantic limit is imposed on service/capability relations. Physical evidence retention and runtime capacity are outside this documentary scope.

# Determinism

Equal declared input editions, scope and evidence references preserve the same meaning regardless of presentation order. Changes in scope or attribution are visible rather than merged by names.

# Resource safety

Use invented, non-personal examples only. No actual policy changes, repository configuration, service operation, secrets, logs or private records are required to review this description.

# Errors

Unattributed, mismatched or absent evidence remains specifically unresolved, Blocked, Failed or NotRun as applicable; it cannot be relabeled Pass. Do not infer an approval or authoritative decision.

# Serialization

Illustrative documentary fields: Service reference, capability descriptor ref and provenance. This is not a new executable schema or wire format.

# Testing

Proposed case `META139-532` — NotRun: Synthetic services S1 and S2 both list capability C1; C1 is a shared logical label, not a third deployed service. This acceptance case evaluates the documentary distinction only; no runtime behavior is asserted.
