# Ownership

This file owns the proposed documentary boundary for document identity and digest equivalence report fixture. Exact master path: `rust/apps/store-move/docs/verification/DOCUMENT_VERIFICATION.md`. Source: [STORE-MOVE-DESIGN.md](../../STORE-MOVE-DESIGN.md) line 2819, SHA-256 `dc4e104a75baee27b2a3e7db4b280379df0270c168b008f1d85b00106cd24cb6`. Main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138–142 overlays.

# Does not own

This file does not own opening or transferring live records, active configuration, actual permission decisions, financial effects, real credential access, network dispatch, deployment or live command execution.

# Invariants

- Proposed documentary record fields: `DocumentVerificationCase{source_document_ref,destination_document_ref,source_digest_ref,target_digest_ref,comparison_report_ref}`; explicit absent, unknown and conflicting evidence must remain distinct.
- Specific acceptance relation: if same filename but different reported digests, mark equivalence unverified.
- Every cited report is attributable to its owner and exact input revision; no report alone implies an effect outside its scope.

# Integration

```text
document identity and digest equivalence report fixture source inventory
    ↓
rust/apps/store-move/docs/verification/DOCUMENT_VERIFICATION.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the count of independent document identity and digest equivalence report fixture records. Processing pages are bounded by available resources without silently truncating declared scope or changing references.

# Determinism

An identical versioned record and fixture yields the same classification: mark equivalence unverified. Input revisions and ownership are retained separately from display labels and presentation order.

# Resource safety

Review synthetic metadata or pinned static definitions only; never retrieve private live payloads or secret values. Incomplete evidence inventories remain explicitly partial.

# Errors

The specific discrepancy (same filename but different reported digests) is an attributable review finding. Distinguish missing, stale, malformed and conflicting references; an unverified outcome is not a completed outcome.

# Serialization

Define a versioned documentary envelope containing `DocumentVerificationCase{source_document_ref,destination_document_ref,source_digest_ref,target_digest_ref,comparison_report_ref}`, input revision and classification. Opaque identifiers must remain exact, absent versus empty distinct, and origin evidence immutable. No live protocol or active runtime configuration is introduced.

# Testing

- `APPS143-RUST-APPS-STORE-MOVE-DOCS-VERIFICATION-DOCUMENT-VERIFICATION-MD` — **NotRun (proposed synthetic example)**: same filename but different reported digests; expected: mark equivalence unverified.
- Synthetic round-trip retains all named fields, source attribution and unresolved classifications; no runtime operation takes place.

Implementation and operational qualification remain held until independent source-owner contracts, governance review and executed acceptance evidence are available.
