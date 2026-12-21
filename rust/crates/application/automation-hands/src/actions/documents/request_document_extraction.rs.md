# Ownership

This file owns the design-only Automation Hands interface for extraction request and opaque extracted result reference. Exact planned location `rust/crates/application/automation-hands/src/actions/documents/request_document_extraction.rs` is specified in `rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md` line 2055. Documents and Multimodal owns the underlying business result or independent provider evidence. Hands owns the documentary request/outcome association and its limitations, not the owner operation.

# Does not own

This contract does not implement dispatch, permission or entitlement evaluation, credential handling, external communication, live device control, financial commitment, or business decision logic. Automation owns rules/occurrences, Runtime owns execution resources, Security and Tenancy own independent authority evidence, Application and the named owner own the business operation; Accounting and Ledger Core/Services own recognition and commitment.

# Invariants

- Fixture boundary: Proposed extraction response has no source document edition. Required documentary outcome: No extraction qualified.
- Request record semantics: immutable action/contract edition, original occurrence and operation identity, Book/context reference, caller-supplied opaque parameter/source revision, dependency outcome citations and externally qualified owner evidence reference (recorded scope, version, status). These are proposed descriptive fields, not authorization or a new wire schema.
- Result record semantics: original operation reference, owner/result type and edition, outcome stage (candidate, acknowledged, accepted, failed or unknown), owner receipt citation where supplied and limitations. Approval evidence is independent from acceptance or commitment.
- Repeated request identity cannot establish another effect; changed source or context is contradictory rather than a duplicate. Unknown after handoff preserves the original operation and unresolved receipt; no automatic resubmission, rollback or terminal result inferred.

# Integration

```text
Automation occurrence / Application intent and qualified opaque owner evidence
    ↓
src/actions/documents/request_document_extraction.rs
    ↓
Documents and Multimodal request or result reference consumer
```

The interface requires matching declarative descriptor and source revision plus appropriate independent owner evidence only when furnished. Effects and protected decisions remain behind existing owner contract; no calling sequence, execution algorithm or permission grants are specified.

# Scalability

No semantic limit is imposed on scoped documentary request and outcome reference sets for extraction request and opaque extracted result reference. Use bounded work and explicit incomplete coverage; resource exhaustion cannot convert unprocessed evidence into success.

# Determinism

Pin original occurrence, action/contract edition, input/context revision and owner result identity. Equivalent source records yield identical documentary status; order, display labels and later revisions cannot rewrite historical evidence.

# Resource safety

Use safe Rust, bounded synthetic fixture data, canonical Common Money/quantity types when relevant and only opaque owner evidence references. No real private data, credentials, parameter contents, external service operation or protected action belongs in a fixture.

# Errors

Separate missing dependency, incompatible edition, mismatched scope, conflicting replay, unknown owner outcome, explicit failure and resource exhaustion. A missing receipt does not prove rollback, abort, posting, delivery, permission or completed owner operation.

# Serialization

Preserve typed reference IDs, source edition, owner-result kind, opaque evidence/receipt references, explicitly unknown states and relevant scope/precision. Use existing approved owner wire contracts; no protected parameter contents or execution procedures are represented.

# Testing

Proposed EXT141-3452 (NotRun). Synthetic fixture: Proposed extraction response has no source document edition. Expected: No extraction qualified. Verify exact original request, source revision and independently returned evidence identity, including repeated identity and unknown result distinctions. No runtime acceptance or protected operation has been performed.
