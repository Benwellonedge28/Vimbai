# Ownership

This file owns the cancellation stream cancellation status reference within Sync Server streaming. Inputs: original stream/operation ID, owner supplied cancellation result and last confirmed progress refs. Output is a typed opaque supplied-result/reference projection with original operation identity, independent evidence status and completeness.
Exact owner-local source anchor: `rust/apps/sync-server/src/streaming/cancellation.rs`, master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1111`.

# Does not own

This file does not own actual networking, transfers, execution, registration, credentials, keys, cryptography, protected data, authorization, Book management, replica conflict resolution, sequence allocation, checkpoint calculation, persistence mutation or financial posting. Runtime, Wire, Offline Sync and canonical storage/content owners retain their respective authoritative behaviours; host delivery/receipt is not a second implementation.

# Invariants

- cancellation request not confirmed effect or reversal; no cancellation operation.
- Original operation/scope identity, source record revision and externally supplied owner evidence remain independently versioned and preserved.
- Received, accepted, provisional, unknown, durably replicated and financial posted status are distinct; missing result never implies abort, completion or permission.

# Integration

```text
Scoped opaque request and supplied owner result references
    ↓
cancellation (stream cancellation status reference)
    ↓
Sync Server hosting evidence projection; Runtime, Wire, Offline Sync and canonical storage/content owners
```

Input envelope includes original stream/operation ID, owner supplied cancellation result and last confirmed progress refs. Return status plus original references unchanged, with explicit incomplete or unresolved finding if necessary; never execute owner effects.

# Scalability

No semantic limit is imposed on cancellation evidence records or Book member references. Partition documentary results by scope, original operation and source edition; use bounded incremental review, explicit completeness and cancellation disposition. No arbitrary Book-size limit.

# Determinism

Pin owner/source reference revisions and original operation identity, scope and supplied disposition. Canonically order distinct member identities rather than arrival order. cancellation request not confirmed effect or reversal; no cancellation operation. Replayed evidence cannot invent a new owner result.

# Resource safety

Future implementation uses Safe Rust only. Bound result/member reference buffers under Runtime policy and preserve incomplete progress where budget/cancellation stops processing. No live payload, content bytes, protected data, actual credential or key material is needed; only opaque synthetic metadata.

# Errors

Distinguish missing owner result, stale or incompatible scope/edition, invalid reference, partial outcome, unknown or externally supplied conflict and unavailable evidence. Preserve original operation/record identity, avoid unrelated private details, never infer successful or failed effects.

# Serialization

Use versioned typed opaque reference metadata for original stream/operation ID, owner supplied cancellation result and last confirmed progress refs; preserve original identities and exact source/result edition without interpreting tokens, content, money or cryptographic data. Unknown, incomplete, provisional, incompatible and confirmed evidence are distinct.

# Testing

Proposed synthetic fixture SYNC145-DATA-1111 (NotRun): request cancellation after partial confirmed delivery, final status unknown. Check the stated invariant and exact preservation of original reference identities with equivalent evidence in different arrival order. Missing owner result stays unresolved; no duplicate owner effect, runtime test execution, actual transport or actual authority decision is claimed.
