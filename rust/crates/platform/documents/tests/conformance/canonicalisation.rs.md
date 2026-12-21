# Ownership

This file owns the synthetic canonical document metadata fixture in the documents component, at the master-defined work package `tests/conformance/canonicalisation.rs`. Logical review fields: record_ref, metadata_order, canonical_reference. All values are owner-supplied documentary identifiers, scope and status descriptors. The review artifact describes the referenced evidence without asserting new financial, legal, security or operational facts.

Exact design anchor: `rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md:2027`; checked under nearby root tests at pinned draft `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52` plus Candidates 136 and 138. This owner-local specification is a design-only addition; it does not replace the master or assert any active implementation exists.

# Does not own

This file does not own external communication, data transfer, authorisation, private record collection, source mutation, credential processing, canonical ledger posting or another domain’s business semantics. It does not initiate operations. Other owners supply their own reference and outcome evidence; this component may record the distinction without reimplementing their decisions.

# Invariants

- Unordered equivalent metadata and semantically ordered content remain distinct.
- Provenance, exact revision, applicability and source status remain separate from an artifact's existence. Missing information remains explicit.
- A documentary status or structural validation cannot be promoted to a verified business result, permission or runtime qualification.

# Integration

```text
documents master and owner-supplied documentary references
    ↓
tests/conformance/canonicalisation.rs
    ↓
component reviewer / dependent contract reader
```

The specified artifact binds only the named references and their context. It yields a documented classification with limits or an unresolved finding when required inputs are absent or incompatible. Consumers must retain original owner references rather than reconstruct authority.

# Scalability

No semantic limit is imposed on the number of synthetic canonical document metadata fixture entries. Preserve stable identities, allow incremental review of large inventories, and distinguish partial and complete coverage if a caller-defined resource budget is exhausted. Do not truncate required evidence silently.

# Determinism

The same versioned references, status, scope and supplied context yield the same documentary classification. Order unordered inventories by stable identity while preserving semantically ordered references. No mutable or external ambient state changes the classification.

# Resource safety

Future implementation must remain Safe Rust and operate within explicit budgets with cancellation and resource release. The design requires only synthetic/public metadata and opaque references; it neither reads protected records nor performs network or storage mutations. Incomplete inspection remains unqualified.

# Errors

Report unresolved reference, unsupported mandatory version, incompatible scope, contradictory supplied status, missing assessment, and interrupted review distinctly. Preserve the original identifier and status; an unsupported source cannot silently become default data or successful outcome.

# Serialization

Version the evidence-envelope shape, preserve exact opaque references (record_ref, metadata_order, canonical_reference), source status, scope and provenance, and distinguish explicit absence from a supplied zero or empty value. No credential material, protected content or executable instruction is included. Unknown mandatory field semantics are unsupported, not silently reinterpreted.

# Testing

Proposed synthetic acceptance fixture — A/B metadata order differs; canonical record identity same; content order not assumed.

Assert the specific invariant against swapped revisions, absent mandatory references and repeated identical inputs. Expected classification must distinguish complete versus unassessed evidence; no live action, private data or operational execution is involved. Acceptance: NotRun.
