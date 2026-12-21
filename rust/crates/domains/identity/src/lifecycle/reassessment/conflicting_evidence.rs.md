# Ownership

This file owns the design of conflicting evidence status description at the exact planned owner-local path `src/lifecycle/reassessment/conflicting_evidence.rs`. Documentary source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1460. This is an abstract record-reference/evidence interface specification; it does not implement operations.

# Does not own

The actual authoritative component owns decisions and effects. This document does not own authentication mechanisms, credential handling, authorization, protected information, legal decisions, financial transactions, data movement or executable workflows. No permissions or governing authority follow from a metadata reference.

# Invariants

- Conflicting source descriptions remain attributed separately; the document does not choose a trusted identity claim.
- The cited owner and document edition remain attributable.
- Documentary readiness and operationally verified behavior remain distinct.

# Integration

```text
synthetic owner-attributed conflicting evidence status description description
    ↓
conflicting_evidence abstract reference contract
    ↓
design verification reviewer
```

This is an interface boundary design, not an operational procedure.

# Scalability

No semantic limit is imposed on conflicting evidence descriptions. Resource limits and execution belong to the owning implementation, not these documentary labels.

# Determinism

Equivalent synthetic descriptions retain the same meaning for an identical scope, edition and attribution. Different labels, absent evidence and unverified states remain observable and must not be collapsed into success.

# Resource safety

Use invented, inert labels only, with no credentials, personal records, live endpoints or protected resources. This specification neither stores nor mutates real data.

# Errors

Missing reference attribution, unmatched editions or absent result evidence remain distinct unresolved, Blocked, Failed or NotRun documentary states. They cannot establish actual authorization, commitment or completion.

# Serialization

Proposed descriptive metadata: source refs, record-kind labels, conflict status. These describe abstract interface evidence, not wire or storage mechanisms, secrets or production records.

# Testing

Proposed synthetic case `ID140-7887` — NotRun: Mock source S1 calls a fictional record kind X, source S2 calls it Y. The report labels conflict unresolved rather than selecting the latest display label. The case qualifies this documentary interface distinction only; no actual identity behavior is verified.
