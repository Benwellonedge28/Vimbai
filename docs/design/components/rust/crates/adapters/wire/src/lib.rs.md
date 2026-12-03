

# Canonical value projection at the wire boundary

## 14.1 Document identity

**Work package** Canonical value projection at the wire boundary · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/wire/src/lib.rs` · **Design path** `docs/design/components/rust/crates/adapters/wire/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `a9b70b2c84c8317c9d5afeea17762cf2a43eea89` · **Review** complete

**Authority and responsible component** Wire adapter. Common owns exact money and identifiers. ADR-004 governs API versions.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own shared representation and validation policies at this calculation transport seam. Preserve contractual compatibility for legacy numeric presentation. Keep arithmetic and financial policy with calculators and domain authorities.

## 14.3 Existing implementation

`floats_from_strings` and `floats_from_strings_except` recursively parse all string values as `f64` unless a field name is globally exempt. The fallible parse preserves unparsed text, but conversion can lose precision, textual identifiers and exact scale. `http.rs` serializes and re-parses values in `through`. `assurance.rs` has legacy DTOs and explicit compatibility callers. The API server imports this crate as `bridge` and registers both HTTP wrappers and string handlers.

## 14.4 Architectural design

Select a per-endpoint versioned field schema, validated at the API boundary. New exact contracts carry decimal text and explicit currency reference. Existing endpoints may project approved approximate values only at their response boundary. Remove generic string-tree coercion from exact, signed, persisted and authorization-sensitive routes.

## 14.5 Directory and file structure

`lib.rs` owns common wire primitives. `http.rs` adapts the parsed API surface; `assurance.rs` maps endpoint fields to calculator types. `rust/apps/api-server/src/lib.rs` binds route and version. `common/src/money.rs` and currency contracts own their value semantics. `database/src/lib.rs` owns storage receipts, and only their public DTO travels through any wire serializer.

## 14.6 File-level specifications

Propose per-route structured input/output `decode(input: &[u8], schema: &RouteSchema, budget: &DecodeBudget) -> Result<NormalizedCommand, WireError>` and `encode(&AuthorizedProjection, schema: &RouteSchema) -> Result<WireBody, WireError>` at the composing transport boundary. Legacy approximate projection references exact field paths and declared result shape. Do not require database types as wire dependencies. Exact fields accept decimal strings through common policy and retain the currency catalogue/version, positive or negative amount as permitted, declared scale and representation version. Preserve ID strings byte-for-byte after identifier validation.

## 14.7 Behavioural contracts

Check content/version and resource budget before decode. Reject duplicate keys before materializing a JSON map and treat invalid UTF-8, ambiguous representation and malformed fields as validation failures. Validate integer width and finite approximation where authorized. Provide a versioned deterministic encoding for signed projections using a shared reviewed canonical encoding contract. Exact business values own their typed representation, while byte-ordering rules belong to the signing/serialization profile.

## 14.8 Data contracts

Keep required, optional, explicitly nullable and invalid values distinct. Use stable string encoding for identifiers and exact amounts and explicit calendar/rate reference types where needed. Never encode posted money, exact thresholds, revisions or ledger evidence by recursively interpreting strings. Canonical receipt creation stays within the storage transaction, with only a versioned read projection released at the wire.

## 14.9 Financial invariants

Round only under a named calculator/domain policy. Wire rejects a representation that would turn malformed or absent money into zero. Display-only doubles have no authority to generate a posting, signed artifact or approval digest.

## 14.10 Error handling

Report field path, route version and stable error code with sensitive values removed. Unsupported compatibility is an explicit upgrade response. Nonfinite approximate values fail validation rather than becoming JSON null. Exclude timing and raw value output from authorization errors.

## 14.11 Integration

Existing service registration and seam wrappers stay live during route-by-route migration. Body parsing limits belong to API admission. Validate before dispatch to existing calculators. Version handshake must select schema and output projection together. Ensure cancellation frees parsing resources.

## 14.12 Migration

Inventory route compatibility with exact-field vectors. Freeze legacy representations per route, including fixed string fields such as `budget_year`, while migrating approved clients to a new contract. A field that was converted to a float in old data cannot be recovered as exact without trusted source evidence.

## 14.13 Security and privacy

Separate public calculator input from authenticated command context. Refuse privileged metadata from wire payload. Debug output redacts financial data. Authentication, key use and audit policy belong to the service boundary and signing authority.

## 14.14 Resource management

Use configurable byte, depth, item and decimal-work budgets and bounded output projection. Schema constants describe actual protocol constraints. Reject exhausted work predictably before invoking calculators.

## 14.15 Implementation sequence

Pin field schemas and per-route behavior → build reusable typed decode/encode contracts → lock legacy route fixtures → migrate prioritized exact routes → reconcile API and client negotiation → certify canonical signed projections.

## 14.16 Verification

Plan `numeric_looking_ids_stay_text`, `exact_amount_round_trips_beyond_binary64`, `invalid_duplicate_fields_are_rejected`, `nonfinite_legacy_field_is_rejected`, `version_selects_roundtrip_projection` and `encoding_matches_independent_golden_vectors`. Fuzz raw JSON and oversized nesting and run compatibility tests for actual public calculator routes.

## 14.17 Acceptance criteria

D4 requires reconciled endpoint catalogue, exact per-field schema, canonical signing format authority and consumer migration evidence. Implementation acceptance requires checked precision, deterministic output and documented legacy compatibility for deployed clients.

## 14.18 Outstanding decisions

Finish full assurance endpoint, contract and caller inventory. ADR-004 versioning must be reconciled for routes naming prior compatibility shapes. Canonical signing profile requires cross-implementation review. No tests or freeze claimed.
