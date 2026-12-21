# TEMPLATE SPECIFICATION

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Pin compatible schema, presentation rules, renderer, named locale and approved exact values. Rendering cannot calculate owner facts, run arbitrary host code, or fetch confidential data by default.

## Acceptance and refusal

Same pinned inputs reproduce the qualified normalized output; changed renderer requires new evidence. Missing approved totals are refused.


# Ownership

This file owns versioned templates and safe interpolation.

# Does not own

This file does not own independent authority, storage, disclosure or financial action outside the stated lane.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob 18644c74fc2ea71e52cd82bb67a9412699e9e1eb): The pinned Documents design places this topic in its own owner document.
Proposed qualified behavior: Treat user-visible content as data. Keep original semantic values and render template digest, and only publish verified authorized output.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:367` (`pub fn list_documents(`): Document list filters recorded type and tags without exposing a verified template execution receipt.

Reconciliation rule: Template descriptor, rendered document edition and catalog labels remain explicitly separate records; a tag cannot prove a render from a specific template.

# Integration

```text
authorized source, page or recognition evidence
   ↓
versioned templates and safe interpolation
   ↓
qualified document, review or downstream consumers
```

# Scalability

No semantic limit is imposed on eligible source pages, evidence objects or revisions. Use explicit resource budgets and resumable continuations.

# Determinism

Pin stable identity, authority/version and actual temporal basis.

# Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

# Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

# Testing

File-specific proposed acceptance (NotRun): Synthetic doc D carries tag invoice and no template edition reference; show recorded tag and unknown template provenance rather than choosing a template.

Proposed acceptance IDs DOX07, DOX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
