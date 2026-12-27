# lib.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

An answer passes through this door as the calculator wrote it: amounts stay text. Until 2026-12-27 four calculators had their amounts turned into binary fractions here, by `floats_from_strings`; that function is gone. The four are payment optimization, substantive testing, divestiture and the capital expenditure budget. Their recorded answers in `rust/apps/api-server/tests/parity/` still hold.

**Contract:** TRUST8-027 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/wire/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Export compatible wire types and bounded interpretation, not scope, session or effect authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WireSemanticMappingMissing refuses dropped mandatory field. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-027-A1

Known message roundtrips and unsupported required context is explicitly declined. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Legacy float conversion stays outside exact wire envelopes

### Ownership

This file owns wire compatibility transform and typed exact representation.

### Does not own

This file does not own arithmetic or confirming committed ledger effects.

### Invariants

Retain recursive float conversion only for explicitly selected compatibility. Qualified schema preserves exact decimal field text and typed presence; reject unrepresentable scale before owner invocation rather than use float conversion.

### Integration

~~~text
Versioned envelope and selected profile
   ↓
Legacy float conversion stays outside exact wire envelopes
   ↓
Calculation and ledger interop
~~~

### Scalability

Stream values without coercing other fields on failure.

### Determinism

Pin profile and field ID mapping for repeatability.

### Resource safety

Use safe Rust and sanitized typed errors.

### Errors

PrecisionUnsupported, FieldTypeMismatch, ProfileRequired.

### Serialization

Profile and schema editions, exact decimal and presence tag.

### Testing

**Proposed; NotRun.** Long decimal survives alongside absent, null and zero; requested legacy profile remains separate.

---

## Reconciled contract: Canonical value projection at the wire boundary

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Canonical value projection at the wire boundary

### 14.1 Document identity

**Work package** Canonical value projection at the wire boundary · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/wire/src/lib.rs` · **Design path** `rust/crates/adapters/wire/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `a9b70b2c84c8317c9d5afeea17762cf2a43eea89` · **Review** complete

**Authority and responsible component** Wire adapter. Common owns exact money and identifiers. ADR-004 governs API versions.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own shared representation and validation policies at this calculation transport seam. Preserve contractual compatibility for legacy numeric presentation. Keep arithmetic and financial policy with calculators and domain authorities.

### 14.3 Existing implementation

`floats_from_strings` and `floats_from_strings_except` recursively parse all string values as `f64` unless a field name is globally exempt. The fallible parse preserves unparsed text, but conversion can lose precision, textual identifiers and exact scale. `http.rs` serializes and re-parses values in `through`. `assurance.rs` has legacy DTOs and explicit compatibility callers. The API server imports this crate as `bridge` and registers both HTTP wrappers and string handlers.

### 14.4 Architectural design

Select a per-endpoint versioned field schema, validated at the API boundary. New exact contracts carry decimal text and explicit currency reference. Existing endpoints may project approved approximate values only at their response boundary. Remove generic string-tree coercion from exact, signed, persisted and authorization-sensitive routes.

### 14.5 Directory and file structure

`lib.rs` owns common wire primitives. `http.rs` adapts the parsed API surface; `assurance.rs` maps endpoint fields to calculator types. `rust/apps/api-server/src/lib.rs` binds route and version. `common/src/money.rs` and currency contracts own their value semantics. `database/src/lib.rs` owns storage receipts, and only their public DTO travels through any wire serializer.

### 14.6 File-level specifications

Propose per-route structured input/output `decode(input: &[u8], schema: &RouteSchema, budget: &DecodeBudget) -> Result<NormalizedCommand, WireError>` and `encode(&AuthorizedProjection, schema: &RouteSchema) -> Result<WireBody, WireError>` at the composing transport boundary. Legacy approximate projection references exact field paths and declared result shape. Do not require database types as wire dependencies. Exact fields accept decimal strings through common policy and retain the currency catalogue/version, positive or negative amount as permitted, declared scale and representation version. Preserve ID strings byte-for-byte after identifier validation.

### 14.7 Behavioural contracts

Check content/version and resource budget before decode. Reject duplicate keys before materializing a JSON map and treat invalid UTF-8, ambiguous representation and malformed fields as validation failures. Validate integer width and finite approximation where authorized. Provide a versioned deterministic encoding for signed projections using a shared reviewed canonical encoding contract. Exact business values own their typed representation, while byte-ordering rules belong to the signing/serialization profile.

### 14.8 Data contracts

Keep required, optional, explicitly nullable and invalid values distinct. Use stable string encoding for identifiers and exact amounts and explicit calendar/rate reference types where needed. Never encode posted money, exact thresholds, revisions or ledger evidence by recursively interpreting strings. Canonical receipt creation stays within the storage transaction, with only a versioned read projection released at the wire.

### 14.9 Financial invariants

Round only under a named calculator/domain policy. Wire rejects a representation that would turn malformed or absent money into zero. Display-only doubles have no authority to generate a posting, signed artifact or approval digest.

### 14.10 Error handling

Report field path, route version and stable error code with sensitive values removed. Unsupported compatibility is an explicit upgrade response. Nonfinite approximate values fail validation rather than becoming JSON null. Exclude timing and raw value output from authorization errors.

### 14.11 Integration

Existing service registration and seam wrappers stay live during route-by-route migration. Body parsing limits belong to API admission. Validate before dispatch to existing calculators. Version handshake must select schema and output projection together. Ensure cancellation frees parsing resources.

### 14.12 Migration

Inventory route compatibility with exact-field vectors. Freeze legacy representations per route, including fixed string fields such as `budget_year`, while migrating approved clients to a new contract. A field that was converted to a float in old data cannot be recovered as exact without trusted source evidence.

### 14.13 Security and privacy

Separate public calculator input from authenticated command context. Refuse privileged metadata from wire payload. Debug output redacts financial data. Authentication, key use and audit policy belong to the service boundary and signing authority.

### 14.14 Resource management

Use configurable byte, depth, item and decimal-work budgets and bounded output projection. Schema constants describe actual protocol constraints. Reject exhausted work predictably before invoking calculators.

### 14.15 Implementation sequence

Pin field schemas and per-route behavior → build reusable typed decode/encode contracts → lock legacy route fixtures → migrate prioritized exact routes → reconcile API and client negotiation → certify canonical signed projections.

### 14.16 Verification

Plan `numeric_looking_ids_stay_text`, `exact_amount_round_trips_beyond_binary64`, `invalid_duplicate_fields_are_rejected`, `nonfinite_legacy_field_is_rejected`, `version_selects_roundtrip_projection` and `encoding_matches_independent_golden_vectors`. Fuzz raw JSON and oversized nesting and run compatibility tests for actual public calculator routes.

### 14.17 Acceptance criteria

D4 requires reconciled endpoint catalogue, exact per-field schema, canonical signing format authority and consumer migration evidence. Implementation acceptance requires checked precision, deterministic output and documented legacy compatibility for deployed clients.

### 14.18 Outstanding decisions

Finish full assurance endpoint, contract and caller inventory. ADR-004 versioning must be reconciled for routes naming prior compatibility shapes. Canonical signing profile requires cross-implementation review. No tests or freeze claimed.
