# Ownership

This file owns the encryption binding opaque Content encryption disposition reference within Sync Server content binding. Inputs: original transfer and content version, supplied external encryption-state evidence reference and outcome category. Output is a typed opaque supplied-result/reference projection with original operation identity, independent evidence status and completeness.
Exact owner-local source anchor: `rust/apps/sync-server/src/content_binding/encryption_binding.rs`, master `rust/apps/sync-server/SYNC-SERVER-DESIGN.md:1169`.

# Does not own

This file does not own actual networking, transfers, execution, registration, credentials, keys, cryptography, protected data, authorization, Book management, replica conflict resolution, sequence allocation, checkpoint calculation, persistence mutation or financial posting. Documents, Content owner, Security and canonical storage owners retain their respective authoritative behaviours; host delivery/receipt is not a second implementation.

# Invariants

- no keys, credential handling, encryption/decryption mechanisms or security decisions; opaque metadata only.
- Original operation/scope identity, source record revision and externally supplied owner evidence remain independently versioned and preserved.
- Received, accepted, provisional, unknown, durably replicated and financial posted status are distinct; missing result never implies abort, completion or permission.

# Integration

```text
Scoped opaque request and supplied owner result references
    ↓
encryption binding (opaque Content encryption disposition reference)
    ↓
Sync Server hosting evidence projection; Documents, Content owner, Security and canonical storage owners
```

Input envelope includes original transfer and content version, supplied external encryption-state evidence reference and outcome category. Return status plus original references unchanged, with explicit incomplete or unresolved finding if necessary; never execute owner effects.

# Scalability

No semantic limit is imposed on encryption binding evidence records or Book member references. Partition documentary results by scope, original operation and source edition; use bounded incremental review, explicit completeness and cancellation disposition. No arbitrary Book-size limit.

# Determinism

Pin owner/source reference revisions and original operation identity, scope and supplied disposition. Canonically order distinct member identities rather than arrival order. no keys, credential handling, encryption/decryption mechanisms or security decisions; opaque metadata only. Replayed evidence cannot invent a new owner result.

# Resource safety

Future implementation uses Safe Rust only. Bound result/member reference buffers under Runtime policy and preserve incomplete progress where budget/cancellation stops processing. No live payload, content bytes, protected data, actual credential or key material is needed; only opaque synthetic metadata.

# Errors

Distinguish missing owner result, stale or incompatible scope/edition, invalid reference, partial outcome, unknown or externally supplied conflict and unavailable evidence. Preserve original operation/record identity, avoid unrelated private details, never infer successful or failed effects.

# Serialization

Use versioned typed opaque reference metadata for original transfer and content version, supplied external encryption-state evidence reference and outcome category; preserve original identities and exact source/result edition without interpreting tokens, content, money or cryptographic data. Unknown, incomplete, provisional, incompatible and confirmed evidence are distinct.

# Testing

Proposed synthetic fixture SYNC145-DATA-1169 (NotRun): content reference exists but supplied encryption disposition absent. Check the stated invariant and exact preservation of original reference identities with equivalent evidence in different arrival order. Missing owner result stays unresolved; no duplicate owner effect, runtime test execution, actual transport or actual authority decision is claimed.
