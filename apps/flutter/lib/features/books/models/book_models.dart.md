# File companion: book_models.dart

**Exact source:** [apps/flutter/lib/features/books/models/book_models.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/models/book_models.dart)

**Git blob:** `3ea923452ca9ab2f87a0966995ae2e3503e70758` · 4024 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Preserve invitation aliases without active access

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3ea923452ca9ab2f87a0966995ae2e3503e70758`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Books model and authority

**Typed input and preconditions:** Versioned MembershipState and original token; pinned recognizes pending and invited.

**Required result:** Normalize both aliases to invitation view with no active access

**Failure/no-effect boundary:** Unknown/revoked status remains distinct and cannot be upgraded from cached alias

**Acceptance cases (NotRun):**

- B107-18-A: Both pending tokens display invitation
- B107-18-B: Unknown status cannot become active


## Separate legacy model fallback from qualified classification

### Ownership

This file owns typed Flutter Book payload representation and compatibility decoding.

### Does not own

This file does not own profile creation, Book membership, grants or persistence migration.

### Invariants

The legacy decoder defaults absent or null tier to Personal. The qualified reader preserves absent, explicit null, unknown, valid and conflicting evidence before selecting a profile.

### Integration

~~~text
Book service payload
   ↓
Flutter Book model decoder
   ↓
Book display and action composition
~~~

### Scalability

Decode the current frame or page without a Book count limit; associate unknown tokens with their original records.

### Determinism

Version and exact field presence/value determine classification independent of locale.

### Resource safety

Bound validation to the supplied frame; decoding failure never creates or writes back a Book.

### Errors

Unsupported or conflicting classification is unresolved, not a Book portrayed as Personal.

### Serialization

Preserve the legacy tier wire shape. Version the qualified model and retain the source token separately from its label.

### Testing

Proposed; NotRun. Decode explicit personal, absent tier, explicit null and unsupported future tier. Only the valid explicit token produces qualified Personal; decoding cannot grant a Book action.

Provenance: pinned owner source, line 45; original design case `rust/crates/platform/books/PROFILE-ACCEPTANCE.md#BK73-07`.
