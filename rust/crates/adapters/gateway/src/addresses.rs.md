# addresses.rs design contract

**Contract:** TRUST12-001 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/gateway/src/addresses.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve qualified method/address against published route profile; recognize explicit public routes separately from authentication.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

GatewayAddressUnqualified stops privileged fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST12-001-A1

Wrong method on public alias cannot invoke protected handler. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Declared mounts and runnable profile entries

### Ownership

This file owns manifest ownership resolution and profile availability classification.

### Does not own

This file does not own routing authorization, backend health authority or owner mutation.

### Invariants

Legacy mounts resolve longest whole segment and split served/unserved profile lists. A qualified route record uses declared mount plus local handler registration and current profile edition; missing owner handler must not route through an adjacent prefix. Unserved and unready are distinct and should not imply a proxy fallback.

### Integration

~~~text
Compiled route manifest and active profile/handler inventory
   ↓
Declared mounts and runnable profile entries
   ↓
Gateway readiness and request admission
~~~

### Scalability

Validate the declared mount inventory as a bounded startup artifact and report unresolved mounts.

### Determinism

Manifest and profile editions fix the selected whole-segment owner; reject duplicate conflicting declarations.

### Resource safety

No forwarding for unserved or unverified owner mapping; expose only authorized health metadata.

### Errors

RouteUnsupported, OwnerMappingConflict, OwnerNotReady.

### Serialization

Manifest digest, profile revision, scoped route identity and availability disposition.

### Testing

**Proposed; NotRun.** A manifested route excluded from core profile is unsupported and never forwarded. /books does not accidentally match /book-sync.

---

## Reconciled contract: Gateway manifest validation and path rewriting

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Gateway manifest validation and path rewriting

### 14.1 Document identity

**Work package** Gateway manifest validation and path rewriting · P2, P6, P9

**Status and readiness** D4 implementation-ready, isolated route-table contract, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/gateway/src/addresses.rs` · **Design path** `rust/crates/adapters/gateway/src/addresses.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `9a8290235f12e7c25ddf9849d86069b96faee4b3` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Local gateway adapter owns deterministic profile path mapping. API owns route authorization.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Parse a route manifest into a validated lookup table and map a request path by exact segment prefix. Own neither user authentication nor route access decisions.

### 14.3 Existing implementation

`mounts` returns an empty vector for malformed manifest JSON, skips invalid rows and defaults strip flag to false. `Mount::route` slices by byte length when strip is enabled. `mount_for` performs exact or slash-boundary matching against the supplied order. Local-runtime and sync-server both use this module. The compiled manifest has 143 service rows, distinct canonical paths and boolean strip flags.

### 14.4 Architectural design

Introduce a strict validated parser and safe rewrite in this file. Retain existing wrappers for compatibility until consumers switch to initialization checks. The parsed table is immutable. Request failures are typed; source text remains deployment configuration.

### 14.5 Directory and file structure

Keep parser, mount selection and path rewrite in `addresses.rs`. `gateway.rs` handles HTTP routing, and application startup is responsible for deciding how to report a configuration fault.

### 14.6 File-level specifications

Add `MountTable::parse(json: &str, budget: &MountBudget) -> Result<MountTable, MountConfigError>`, `select(&self, path: &str) -> Option<&Mount>`, `rewrite(&self, path: &str) -> Cow<'_, str>` with an explicit input-tied lifetime, and `partition(&self, names: &[&str]) -> Result<MountPartition, MountConfigError>`. `partition` returns served/other rows in the table's order. Private table fields preserve validation. Use serde derive for typed manifest/row decoding, with the already locked workspace serde declaration added directly to the gateway manifest. `Mount::route` on an unmatched path returns it unchanged using checked `strip_prefix`.

### 14.7 Behavioural contracts

Read a top-level JSON object with exactly one required `services` member containing a nonempty array. Each row must provide a string path and boolean strip flag. Reject duplicate recognized keys with typed serde shapes, duplicate normalized prefixes, missing fields and invalid paths. Unknown fields are accepted because other subsystems own them. A prefix starts with slash, with segments of ASCII letters, digits, dot, underscore, tilde or hyphen, excluding dot and dot-dot segments, empty segments and trailing slash. Sort descending prefix byte length, then ascending prefix bytes. On matched strip emit the suffix, or slash for the exact prefix. Otherwise leave path bytes unchanged. No percent decoding or query parsing.

### 14.8 Data contracts

Compile-time source is `gateway/go/config/services.json`. Profile identifiers are prefix text with the first slash removed. An empty named profile is valid and serves zero mounts. A repeated profile identifier is deduplicated. An absent identifier returns a configuration error. URI caller passes a path component only.

### 14.9 Financial invariants

Pure path rewriting changes no persisted records. It supplies no authorization evidence to financial handlers.

### 14.10 Error handling

Classify invalid JSON shape, row/index invalid, duplicate prefix, unknown member and budget exhaustion. A failed parse yields no table. Request routing preserves an unmatched path for downstream handling.

### 14.11 Integration

`local-runtime::Options::mounts` can consume partition. Sync-server can use the full table. Existing wrappers and default callers remain compatible until their startup migrations are ready. Consumer route selection remains owned by the gateway and API.

### 14.12 Migration

The pinned valid manifest requires no data migration. Introduce strict parser alongside wrappers and use parity fixtures across all pinned rows before switching startup consumers.

### 14.13 Security and privacy

Validate configured segment receivers and use safe slicing. An exact rewrite cannot expand transport authority. Path normalization, URL trust and protected route checks remain mandatory in the caller.

### 14.14 Resource management

Budget manifest UTF-8 bytes, row count and parsed prefix bytes before table admission, using checked cumulative sizes. Match by finite inspected table with a deterministic order. Budget values come from deployment settings, not fixed business limits.

### 14.15 Implementation sequence

Implement independent strict parser → immutable select/rewrite/partition → parity tests → expose to consumers in separate integration changes.

### 14.16 Verification

Plan `strict_manifest_accepts_all_pinned_routes`, `rewrite_keeps_exact_segment_boundary`, `malformed_row_rejects_whole_table`, `unmatched_strip_is_safe`, `partition_is_disjoint_and_complete`, and property tests for longest valid prefix.

### 14.17 Acceptance criteria

Design is implementation-ready for the pure validated parser and rewrite, with complete source and direct caller review. Implementation is accepted when it preserves pinned outputs, refuses invalid tables, and meets budgets. Consumer startup migration remains a separately tracked dependency.

### 14.18 Outstanding decisions

No open decision for this isolated contract. Gateway enforcement and deployment registration qualification remain separate. No tests executed or freeze.
