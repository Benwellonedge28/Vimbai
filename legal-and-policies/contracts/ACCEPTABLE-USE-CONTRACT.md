# Ownership

This file owns the design contract for acceptable-use document edition and applicability binding within legal-and-policies. Planned owner-local location: `legal-and-policies/contracts/ACCEPTABLE-USE-CONTRACT.md`. Exact master anchor: `legal-and-policies/LEGAL-AND-POLICIES-DESIGN.md:2677`. This is a proposed engineering design, not adopted policy, current executable behavior, or verification evidence.

# Does not own

This file does not own legal advice, legal interpretation, actual contract terms, approval, publication or legal/regulatory decisions; independent qualified reviewers and existing platform owners retain those responsibilities.

# Invariants

- A draft use-policy reference must never classify a user's conduct; only an owner-reviewed finding can be imported.
- Preserve scoped identities, exact source edition, authoritative result provenance and review status independently. A missing or unsupported reference remains explicit; it is not a qualified success.

# Integration

```text
versioned document, scope and externally supplied review evidence
    ↓
acceptable-use document edition and applicability binding
    ↓
document resolver or synthetic conformance reviewer
```

Producer supplies exact reference scope and revision. The consumer receives a descriptive state or comparison finding, not an instruction to perform an external effect.

# Scalability

No semantic limit is imposed on valid acceptable-use document edition and applicability binding records. Configurable page, temporary storage and review-work budgets may defer or interrupt review; continuation retains the original revision and scope. Explicitly distinguish partial and complete evidence.

# Determinism

Pin source snapshot, identity, declared edition and relevant observation cut before resolving policy_doc_ref. Use stable identity order for record comparisons, preserve distinct revisions, and retain unresolved conflicts rather than selecting an arrival-order winner.

# Resource safety

Retain minimal opaque evidence references, not customer legal records, secret values or personal information. No external communication, deletion, processing, publication or actual legal determination is performed. Validate referenced inputs within configured resource budgets and retain incomplete or interrupted status without corrupting previous records.

# Errors

Distinguish missing reference, version or scope mismatch, unsupported schema, conflicting evidence, incomplete observation and unavailable authoritative outcome. Do not synthesize a successful result from absence or unknown status; report the specific invariant mismatch without private diagnostics.

# Serialization

Version a descriptive envelope with `policy_doc_ref, edition, applicable_service_refs, owner_review_ref`, source edition, result kind and review status. Identifiers are opaque stable references rather than display labels; digests identify actual bytes where required. Preserve explicit absent, Unknown, NotRun, Blocked, Failed and independently confirmed outcomes without collapsing them.

# Testing

Proposed synthetic case EXT140-545 (NotRun): Two service editions have different use-policy references; an unreviewed reference leaves applicability unresolved. Check the named scoped observations before and after comparison and retain exact historical evidence. A result for a changed scope or input revision must not inherit the earlier qualification. No executable test or real operation has been performed.
