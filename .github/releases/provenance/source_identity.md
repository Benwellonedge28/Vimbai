# Ownership

This file owns the descriptive design of release source reference provenance. Its exact architecture anchor is `.github/GITHUB-DESIGN.md` line 1798 (`source_identity.md`), with pinned owner evidence at `.github/GITHUB-DESIGN.md`. It is a documentary clarification, not an executable workflow, authority, policy approval, or implementation.

# Does not own

This file does not own repository permissions, legal or compliance determinations, live deployments, policy enforcement, credentials, protected information, or mutations. Authoritative component contracts and actual independently attributed verification remain distinct.

# Invariants

- Source revision and artifact provenance are distinct; a branch name does not identify immutable source bytes.
- Missing evidence cannot silently become a pass or grant.
- This document cannot create a second authoritative owner.

# Integration

```text
synthetic owner-attributed release source reference provenance description
    ↓
this documentary reference contract
    ↓
design verification reviewer
```

This is a conceptual description, not instructions for operational execution.

# Scalability

No semantic limit is imposed on source provenance records. Physical evidence retention and runtime capacity are outside this documentary scope.

# Determinism

Equal declared input editions, scope and evidence references preserve the same meaning regardless of presentation order. Changes in scope or attribution are visible rather than merged by names.

# Resource safety

Use invented, non-personal examples only. No actual policy changes, repository configuration, service operation, secrets, logs or private records are required to review this description.

# Errors

Unattributed, mismatched or absent evidence remains specifically unresolved, Blocked, Failed or NotRun as applicable; it cannot be relabeled Pass. Do not infer an approval or authoritative decision.

# Serialization

Illustrative documentary fields: Release artifact ref, source revision ref and attribution status. This is not a new executable schema or wire format.

# Testing

Proposed case `META139-274` — NotRun: Mock artifact A1 cites source label main but no revision; A2 cites revision R1. The first lacks a source identity observation. This acceptance case evaluates the documentary distinction only; no runtime behavior is asserted.
