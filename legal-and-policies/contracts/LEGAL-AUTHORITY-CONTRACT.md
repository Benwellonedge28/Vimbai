# Ownership

This file owns the design contract for reference to externally reviewed document owner/contracting entity and approval evidence within legal-and-policies. Planned owner-local location: `legal-and-policies/contracts/LEGAL-AUTHORITY-CONTRACT.md`. Exact master anchor: `legal-and-policies/LEGAL-AND-POLICIES-DESIGN.md:2660`. This is a proposed engineering design, not adopted policy, current executable behavior, or verification evidence.

# Does not own

This file does not own legal advice, legal interpretation, actual contract terms, approval, publication or legal/regulatory decisions; independent qualified reviewers and existing platform owners retain those responsibilities.

# Invariants

- Authority reference is not an authority grant; document approval and publication authority are independent.
- Preserve scoped identities, exact source edition, authoritative result provenance and review status independently. A missing or unsupported reference remains explicit; it is not a qualified success.

# Integration

```text
versioned document, scope and externally supplied review evidence
    ↓
reference to externally reviewed document owner/contracting entity and approval evidence
    ↓
document resolver or synthetic conformance reviewer
```

Producer supplies exact reference scope and revision. The consumer receives a descriptive state or comparison finding, not an instruction to perform an external effect.

# Scalability

No semantic limit is imposed on valid reference to externally reviewed document owner/contracting entity and approval evidence records. Configurable page, temporary storage and review-work budgets may defer or interrupt review; continuation retains the original revision and scope. Explicitly distinguish partial and complete evidence.

# Determinism

Pin source snapshot, identity, declared edition and relevant observation cut before resolving document_ref. Use stable identity order for record comparisons, preserve distinct revisions, and retain unresolved conflicts rather than selecting an arrival-order winner.

# Resource safety

Retain minimal opaque evidence references, not customer legal records, secret values or personal information. No external communication, deletion, processing, publication or actual legal determination is performed. Validate referenced inputs within configured resource budgets and retain incomplete or interrupted status without corrupting previous records.

# Errors

Distinguish missing reference, version or scope mismatch, unsupported schema, conflicting evidence, incomplete observation and unavailable authoritative outcome. Do not synthesize a successful result from absence or unknown status; report the specific invariant mismatch without private diagnostics.

# Serialization

Version a descriptive envelope with `document_ref, owner_ref, contracting_entity_ref, approval_evidence_ref`, source edition, result kind and review status. Identifiers are opaque stable references rather than display labels; digests identify actual bytes where required. Preserve explicit absent, Unknown, NotRun, Blocked, Failed and independently confirmed outcomes without collapsing them.

# Testing

Proposed synthetic case EXT140-724 (NotRun): A document has owner review but no publication evidence; do not label it published. Check the named scoped observations before and after comparison and retain exact historical evidence. A result for a changed scope or input revision must not inherit the earlier qualification. No executable test or real operation has been performed.
