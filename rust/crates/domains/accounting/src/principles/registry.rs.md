<!-- Accounting registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/principles/registry.rs` responsibility in the Accounting design. Use immutable principle rule identifiers and versions. Publish a new version only after unique effective coverage and approval; retain old revisions for replay. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority; no external dispatch, physical control, or financial effect.

# Invariants

Validate scoped `DecisionScope, PrincipleId, PrincipleRevision, Cutoff, EvidenceRef` before evaluation. Use immutable principle rule identifiers and versions. Publish a new version only after unique effective coverage and approval; retain old revisions for replay. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

# Integration

~~~text
Approved accounting rule and Book-scoped evidence
   ↓
Accounting registry contract
   ↓
Accounting qualification result
~~~

# Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

# Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

# Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

# Errors

Distinguish `MissingScope or UnknownSelector` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

# Serialization

Version `DecisionScope, PrincipleId, PrincipleRevision, Cutoff, EvidenceRef` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

# Testing

**Proposed; NotRun.** **Conflicting applicability / NotRun.** Two admitted rules overlap on the same Book, purpose, priority and cutoff. Reversing file load order must produce the same Conflict with both rule IDs. No automatic financial action. Separate synthetic fixture: Reuse the display label of registry on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.

## As built, 2027-01-02

Built in `principles/registry.rs`. Tested by `versions_are_immutable_and_coverage_unique`.
