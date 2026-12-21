# Ownership

This file owns the exact category child descriptor family interface. Exact proposed source role appears at [Sync Server master](../../../SYNC-SERVER-DESIGN.md#L836), line 836. Master lines 820–845 and 3610–3623 require coordinated reorganisation of the existing flat [`rust/apps/sync-server/src/surface.rs`](../../surface.rs) with no competing implementation. Current source SHA-256 `e34aa50e720975a354bdeadc3896fedb5da651d1c09c41dbaa26297091af9365`; no source changes are made here.

Exact declared direct child contracts:

- [`rust/apps/sync-server/src/surface/categories/identity.rs.md`](identity.rs.md) SHA-256 `a083ef11ee4c5373fc233da91ba1dd9760830a28fb7f78dcf89d81addb770d03`
- [`rust/apps/sync-server/src/surface/categories/books.rs.md`](books.rs.md) SHA-256 `75f2817bdfb1eee141fb7f6c973949ec94eabc2edcedf1a865a390c017099625`
- [`rust/apps/sync-server/src/surface/categories/devices.rs.md`](devices.rs.md) SHA-256 `ec5b06777308d6d36c15277fa41ada3500b56773b52cf52a1bbc704945ac0805`
- [`rust/apps/sync-server/src/surface/categories/synchronisation.rs.md`](synchronisation.rs.md) SHA-256 `071ef5a23b6981e0f4df822422623e32577c4509c19e0f3ad654517da12c86dd`
- [`rust/apps/sync-server/src/surface/categories/content.rs.md`](content.rs.md) SHA-256 `11f3f9352e2aa5c0a9a3596379d51298ae9b798e469f9f8dc8191beb4046425c`
- [`rust/apps/sync-server/src/surface/categories/health.rs.md`](health.rs.md) SHA-256 `787c384f9f98da4f9b269bc7a5c2acdd491fe03710d2085e8ee1d621f9b49591`

# Does not own

This file does not own registry mutation, routing execution, access/identity decisions, cryptographic operations, private records, runtime authorization or the current public flat-module boundary. Authoritative owners retain all real outcomes.

# Invariants

Preserve opaque original owner identity, scope, revision and observation evidence. Remove only the declared health category child from the complete six-child fixture; structural family remains incomplete. Structural presence is not proof of actual permission, qualified security, transport success or financial posting.

# Integration

```text
owner-supplied surface descriptor and synthetic scoped result
    ↓
categories/mod.rs future documentary boundary
    ↓
existing Sync Server compatibility interface or qualified evidence consumer
```

The current flat source remains the active implementation until coordinated future source refactor and compatibility qualification.

# Scalability

No semantic limit is imposed on legitimate scoped descriptor/observation records. Bound actual fixture work with explicit partial status; retain original identities and release resources.

# Determinism

Pin scope, owner registry edition, original record identity and fixture inputs. Equivalent input yields equivalent proposed correlation; absence remains distinct from explicit refusal, and historical evidence cannot be silently reused for a changed revision.

# Resource safety

Safe Rust when implemented. Isolated synthetic fixtures, opaque record IDs only; no credentials, live networking, state mutation or actual permission decisions. Bounded work, cancellation and cleanup preserve incomplete status.

# Errors

Distinguish missing observation, mismatched scope, version conflict, invalid metadata and incomplete work; retain affected original IDs. Do not infer successful access from a structural descriptor or missing denial.

# Serialization

Use versioned scoped owner references, source identities, revision, observation status and explicit completeness. Do not persist credentials, private record contents or live operational payloads. Unknown, absent, malformed and explicit negative evidence remain distinct.

# Testing

**Proposed; NotRun.** SYNC145-surface-categories-mod: Remove only the declared health category child from the complete six-child fixture; structural family remains incomplete. Repeat the identical pinned fixture and compare scope, original identity and evidence distinction. No runtime, authorization or migration acceptance is claimed.
