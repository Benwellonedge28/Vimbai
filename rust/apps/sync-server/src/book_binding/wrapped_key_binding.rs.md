# Ownership

This file owns the wrapped key binding opaque Book-content availability status reference within Sync Server book binding. Inputs: Book/content opaque identity, version and externally supplied availability/disposition reference only, no key material or protected data. Output is a typed opaque supplied-result/reference projection with original operation identity, independent evidence status and completeness.
Exact owner-local source anchor: `rust/apps/sync-server/src/book_binding/wrapped_key_binding.rs`, master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1210`.

# Does not own

This file does not own actual networking, transfers, execution, registration, credentials, keys, cryptography, protected data, authorization, Book management, replica conflict resolution, sequence allocation, checkpoint calculation, persistence mutation or financial posting. Books, Identity, Security and Offline Sync retain their respective authoritative behaviours; host delivery/receipt is not a second implementation.

# Invariants

- does not receive, process, distribute or expose keys/credential references or encryption operations; Books/Security owner retain all semantics.
- Original operation/scope identity, source record revision and externally supplied owner evidence remain independently versioned and preserved.
- Received, accepted, provisional, unknown, durably replicated and financial posted status are distinct; missing result never implies abort, completion or permission.

# Integration

```text
Scoped opaque request and supplied owner result references
    ↓
wrapped key binding (opaque Book-content availability status reference)
    ↓
Sync Server hosting evidence projection; Books, Identity, Security and Offline Sync
```

Input envelope includes Book/content opaque identity, version and externally supplied availability/disposition reference only, no key material or protected data. Return status plus original references unchanged, with explicit incomplete or unresolved finding if necessary; never execute owner effects.

# Scalability

No semantic limit is imposed on wrapped key binding evidence records or Book member references. Partition documentary results by scope, original operation and source edition; use bounded incremental review, explicit completeness and cancellation disposition. No arbitrary Book-size limit.

# Determinism

Pin owner/source reference revisions and original operation identity, scope and supplied disposition. Canonically order distinct member identities rather than arrival order. does not receive, process, distribute or expose keys/credential references or encryption operations; Books/Security owner retain all semantics. Replayed evidence cannot invent a new owner result.

# Resource safety

Future implementation uses Safe Rust only. Bound result/member reference buffers under Runtime policy and preserve incomplete progress where budget/cancellation stops processing. No live payload, content bytes, protected data, actual credential or key material is needed; only opaque synthetic metadata.

# Errors

Distinguish missing owner result, stale or incompatible scope/edition, invalid reference, partial outcome, unknown or externally supplied conflict and unavailable evidence. Preserve original operation/record identity, avoid unrelated private details, never infer successful or failed effects.

# Serialization

Use versioned typed opaque reference metadata for Book/content opaque identity, version and externally supplied availability/disposition reference only, no key material or protected data; preserve original identities and exact source/result edition without interpreting tokens, content, money or cryptographic data. Unknown, incomplete, provisional, incompatible and confirmed evidence are distinct.

# Testing

Proposed synthetic fixture SYNC145-DATA-1210 (NotRun): Book descriptor exists but required external availability outcome missing. Check the stated invariant and exact preservation of original reference identities with equivalent evidence in different arrival order. Missing owner result stays unresolved; no duplicate owner effect, runtime test execution, actual transport or actual authority decision is claimed.
