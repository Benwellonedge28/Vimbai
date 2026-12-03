

# HTTP calculator adaptation and error projection

## 14.1 Document identity

**Work package** HTTP calculator adaptation and error projection · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/wire/src/http.rs` · **Design path** `docs/design/components/rust/crates/adapters/wire/src/http.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5553d4a36856de35326e6e03fb8583ec33f35638` · **Review** complete

**Authority and responsible component** Wire HTTP facade adapts parsed values. The API server owns route and transport policy.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own conversion from parsed HTTP calculator input to endpoint-specific wire projection. Share the calculator and response contract with stable string callers.

## 14.3 Existing implementation

`through` serializes the incoming Value, calls a string handler, then parses the response. `view!` generates service wrappers, and the API calculator registry selects them. A parsed Value has already lost duplicate-key evidence, so strict validation must happen at or before the request parser.

## 14.4 Architectural design

Select a shared typed adapter by registered operation and version. Keep old wrappers during compatibility migration. Return structured failures to the API without changing business calculators or accepting authorization attributes through requests.

## 14.5 Directory and file structure

`http.rs` owns parsed adapters, `lib.rs` shared wire policy, `assurance.rs` endpoint mappings, and API `lib.rs` raw body/version selection. Update actual route bindings as each version is qualified.

## 14.6 File-level specifications

Propose `adapt(operation, version, input: &ValidatedValue, budget) -> Result<WireProjection, WireError>`. `ValidatedValue` carries the schema version and proof of raw input validation and cannot be constructed by generic clients.

## 14.7 Behavioural contracts

Validate schema match before delegation. Read public input only and reject unsupported versions. Use a single typed conversion within the endpoint path. Preserve deterministic output and ensure the caller sees the projected result for the requested version.

## 14.8 Data contracts

Fields and response shape are schema-owned. Refer to canonical wire rules for exact decimal strings, IDs and null/absence. Compatibility-only approximate fields are explicit projections.

## 14.9 Financial invariants

Output cannot become ledger evidence without a separate domain contract and persistence workflow. No money rounding at this layer.

## 14.10 Error handling

Return unsupported version, field validation, calculation failure or invalid projector output distinctly. Include normalized field path only. Transport owns HTTP status mapping.

## 14.11 Integration

After strict raw parse, dispatch to the versioned adapter, then serialize under the selected response budget. Verify normal route registration and preserve compatibility with current Value-taking endpoints.

## 14.12 Migration

Freeze current wrapper responses for legacy versions. Replace string round trips incrementally after typed route/schema parity. Raw-input strictness may require a new contract version where legacy requests would be refused.

## 14.13 Security and privacy

Prevent body facts from becoming authenticated context. Redact protected field values and mark corrupt response schema as server failure. Use no storage or entitlement authority.

## 14.14 Resource management

Apply API-configured maximum body size, decode work, response size and cancellation. Avoid serializing the same accepted value twice for new versions.

## 14.15 Implementation sequence

Inventory wrapper bindings → stage typed inputs and errors → migrate one route and compare fixtures → qualify remaining selected versions.

## 14.16 Verification

Plan `http_and_string_callers_share_typed_projection`, `duplicate_keys_fail_before_value_materialization`, `wrong_version_does_not_dispatch`, and `response_schema_violation_is_typed`.

## 14.17 Acceptance criteria

Acceptance requires actual registered routes and legacy contract fixtures to match; exact version round trips preserve precision. D4 requires complete per-wrapper schema mapping.

## 14.18 Outstanding decisions

Map remaining assurance and application wrapper consumers and approve route-specific compatibility decisions. No tests or freeze.
