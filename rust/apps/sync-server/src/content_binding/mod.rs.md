# Ownership

This file owns the mod named direct child facade contract within Sync Server content binding. Inputs: scoped original operation and opaque owner references, direct child contract identities `authorisation_binding.rs.md`, `chunk_binding.rs.md`, `completion.rs.md`, `content_reference.rs.md`, `continuation_binding.rs.md`, `document_binding.rs.md`, `download_binding.rs.md`, `encryption_binding.rs.md`, `integrity_binding.rs.md`, `upload_binding.rs.md`. Output is a typed opaque supplied-result/reference projection with original operation identity, independent evidence status and completeness.
Exact owner-local source anchor: `rust/apps/sync-server/src/content_binding/mod.rs`, master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1162`.

# Does not own

This file does not own actual networking, transfers, execution, registration, credentials, keys, cryptography, protected data, authorization, Book management, replica conflict resolution, sequence allocation, checkpoint calculation, persistence mutation or financial posting. Documents, Content owner, Security and canonical storage owners retain their respective authoritative behaviours; host delivery/receipt is not a second implementation.

# Invariants

- facade only exposes the enumerated direct child interfaces, preserves child-specific source/result statuses, delegates all semantics and actual effects to authoritative owners; no duplicate source/config or runtime.
- Original operation/scope identity, source record revision and externally supplied owner evidence remain independently versioned and preserved.
- Received, accepted, provisional, unknown, durably replicated and financial posted status are distinct; missing result never implies abort, completion or permission.

# Integration

```text
Scoped opaque request and supplied owner result references
    ↓
mod (named direct child facade contract)
    ↓
Sync Server hosting evidence projection; Documents, Content owner, Security and canonical storage owners
```

Input envelope includes scoped original operation and opaque owner references, direct child contract identities `authorisation_binding.rs.md`, `chunk_binding.rs.md`, `completion.rs.md`, `content_reference.rs.md`, `continuation_binding.rs.md`, `document_binding.rs.md`, `download_binding.rs.md`, `encryption_binding.rs.md`, `integrity_binding.rs.md`, `upload_binding.rs.md`. Return status plus original references unchanged, with explicit incomplete or unresolved finding if necessary; never execute owner effects.

# Scalability

No semantic limit is imposed on mod evidence records or Book member references. Partition documentary results by scope, original operation and source edition; use bounded incremental review, explicit completeness and cancellation disposition. No arbitrary Book-size limit.

# Determinism

Pin owner/source reference revisions and original operation identity, scope and supplied disposition. Canonically order distinct member identities rather than arrival order. facade only exposes the enumerated direct child interfaces, preserves child-specific source/result statuses, delegates all semantics and actual effects to authoritative owners; no duplicate source/config or runtime. Replayed evidence cannot invent a new owner result.

# Resource safety

Future implementation uses Safe Rust only. Bound result/member reference buffers under Runtime policy and preserve incomplete progress where budget/cancellation stops processing. No live payload, content bytes, protected data, actual credential or key material is needed; only opaque synthetic metadata.

# Errors

Distinguish missing owner result, stale or incompatible scope/edition, invalid reference, partial outcome, unknown or externally supplied conflict and unavailable evidence. Preserve original operation/record identity, avoid unrelated private details, never infer successful or failed effects.

# Serialization

Use versioned typed opaque reference metadata for scoped original operation and opaque owner references, direct child contract identities `authorisation_binding.rs.md`, `chunk_binding.rs.md`, `completion.rs.md`, `content_reference.rs.md`, `continuation_binding.rs.md`, `document_binding.rs.md`, `download_binding.rs.md`, `encryption_binding.rs.md`, `integrity_binding.rs.md`, `upload_binding.rs.md`; preserve original identities and exact source/result edition without interpreting tokens, content, money or cryptographic data. Unknown, incomplete, provisional, incompatible and confirmed evidence are distinct.

# Testing

Proposed synthetic fixture SYNC145-DATA-1162 (NotRun): each exact direct child contract resolves and a missing supplied owner result remains unknown; no transport or grant is implemented. Check the stated invariant and exact preservation of original reference identities with equivalent evidence in different arrival order. Missing owner result stays unresolved; no duplicate owner effect, runtime test execution, actual transport or actual authority decision is claimed.
