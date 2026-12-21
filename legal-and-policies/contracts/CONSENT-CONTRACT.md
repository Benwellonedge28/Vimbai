# Ownership

This file owns the design contract for consent document scope, presentation and independently recorded withdrawal references within legal-and-policies. Planned owner-local location: `legal-and-policies/contracts/CONSENT-CONTRACT.md`. Exact master anchor: `legal-and-policies/LEGAL-AND-POLICIES-DESIGN.md:2700`. This is a proposed engineering design, not adopted policy, current executable behavior, or verification evidence.

# Does not own

This file does not own legal advice, legal interpretation, actual contract terms, approval, publication or legal/regulatory decisions; independent qualified reviewers and existing platform owners retain those responsibilities.

# Invariants

- Withdrawal is an independent event and not deletion of historic consent; scope expansion requires separate evidence.
- Preserve scoped identities, exact source edition, authoritative result provenance and review status independently. A missing or unsupported reference remains explicit; it is not a qualified success.

# Integration

```text
versioned document, scope and externally supplied review evidence
    ↓
consent document scope, presentation and independently recorded withdrawal references
    ↓
document resolver or synthetic conformance reviewer
```

Producer supplies exact reference scope and revision. The consumer receives a descriptive state or comparison finding, not an instruction to perform an external effect.

# Scalability

No semantic limit is imposed on valid consent document scope, presentation and independently recorded withdrawal references records. Configurable page, temporary storage and review-work budgets may defer or interrupt review; continuation retains the original revision and scope. Explicitly distinguish partial and complete evidence.

# Determinism

Pin source snapshot, identity, declared edition and relevant observation cut before resolving consent_scope_ref. Use stable identity order for record comparisons, preserve distinct revisions, and retain unresolved conflicts rather than selecting an arrival-order winner.

# Resource safety

Retain minimal opaque evidence references, not customer legal records, secret values or personal information. No external communication, deletion, processing, publication or actual legal determination is performed. Validate referenced inputs within configured resource budgets and retain incomplete or interrupted status without corrupting previous records.

# Errors

Distinguish missing reference, version or scope mismatch, unsupported schema, conflicting evidence, incomplete observation and unavailable authoritative outcome. Do not synthesize a successful result from absence or unknown status; report the specific invariant mismatch without private diagnostics.

# Serialization

Version a descriptive envelope with `consent_scope_ref, presentation_ref, consent_ref, withdrawal_ref, effective_time`, source edition, result kind and review status. Identifiers are opaque stable references rather than display labels; digests identify actual bytes where required. Preserve explicit absent, Unknown, NotRun, Blocked, Failed and independently confirmed outcomes without collapsing them.

# Testing

Proposed synthetic case EXT140-615 (NotRun): Withdraw consent for scope A but retain independent B and original A evidence. Check the named scoped observations before and after comparison and retain exact historical evidence. A result for a changed scope or input revision must not inherit the earlier qualification. No executable test or real operation has been performed.
