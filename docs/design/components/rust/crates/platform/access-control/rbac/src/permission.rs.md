

# Permission token and pattern parsing

## 14.1 Document identity

**Work package** Permission token and pattern parsing · P2, P6, P9

**Status and readiness** D4 implementation-ready, isolated parser and matcher, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/permission.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/rbac/src/permission.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `7855b827b159f771e2caa6e28a8af5136387b436` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** RBAC permission vocabulary. Application route registry owns which permission names are issued.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own structural parsing and matching of requested permissions and policy patterns. Provide a strict independent API for future policy consumers while preserving existing interpretation for their migration period.

## 14.3 Existing implementation

`Permission::parse` uses split_once and trims both sides. Public fields and constructor allow unchecked values. `pattern_covers` interprets a whole-segment wildcard. Existing test cases pin a canonical example, trim and wildcard shapes. `role.rs` and `store.rs` are direct production consumers of the current permissive parser.

## 14.4 Architectural design

Use separate opaque request and pattern types. A structural parser accepts a validated token only. Namespace registration is a separate validator injected by role/catalogue composition. Retain existing public compatibility API for old rows.

## 14.5 Directory and file structure

Keep value types and parsers in `permission.rs`. Add tests in existing `src/tests.rs`. The catalogue owns legacy deny import, and the evaluator owns allow/deny combination.

## 14.6 File-level specifications

Add `PermissionRequest::parse(text: &str) -> Result<Self, PermissionParseError>`, `PermissionPattern::parse(text: &str) -> Result<Self, PermissionParseError>`, and `PermissionPattern::covers(&self, request: &PermissionRequest) -> bool`. `canonical()` returns the two normalized segments joined by ASCII colon. Expose borrowed segment views. The pattern segments represent literal or wildcard explicitly. Neither strict parse type derives unchecked Deserialize.

## 14.7 Behavioural contracts

Process exactly one ASCII colon. Trim ASCII space/tab at each segment boundary. A literal must be a nonempty UTF-8 string containing no whitespace, control characters, colon, wildcard or bang. Case and Unicode bytes are preserved. The exact single character asterisk is accepted only as a pattern segment. Apply left-to-right segment validation. Matching is literal byte equality or wildcard on both corresponding segments. Normalize historical deny prefixes in role import, never in strict parsing.

## 14.8 Data contracts

Canonical string serialization is lossless after trimming. Do not interpret an unknown resource/action as wildcard. Any further restrictions on registered names or capability scope belong to the application registry.

## 14.9 Financial invariants

A matched pattern represents one predicate on a role. It does not authorize a financial mutation or satisfy role assignment, tenant scope, ABAC or ledger gates.

## 14.10 Error handling

Return `DelimiterCount`, `EmptySegment`, `InvalidCharacter` or `WildcardInRequest` with consistent precedence, delimiter first, then segments left-to-right. Malformed pattern parsing cannot yield a match. Diagnostic codes omit raw tokens by default.

## 14.11 Integration

Catalogue and facade keep existing parser until they can validate snapshots and migrate roles. Once ready, pass typed request/pattern through evaluation. Use exact parsed values when indexing, comparing or explaining permissions.

## 14.12 Migration

Retain legacy deserialize types unchanged. Compile existing data in a migration dry run, report malformed previously accepted tokens and explicit deny marker translations, and activate new policy only after the separate import contract is verified.

## 14.13 Security and privacy

Treat parser input as untrusted text from a request, policy file or imported row. Parsing constructs only syntactic values, not authority. Protect token details in errors.

## 14.14 Resource management

Work is linear in input bytes. Allocate only accepted segment data. Policy admission handles configurable request and input-size budgets. Parser introduces no capability ceiling.

## 14.15 Implementation sequence

Add types and pure parser → add check/test vectors → exercise compatibility tests → expose optional adoption to catalogue/facade under their separate designs.

## 14.16 Verification

Plan `strict_request_round_trips`, `strict_request_refuses_wildcards`, `strict_pattern_honours_whole_segment_wildcards`, `strict_parser_rejects_extra_delimiters_and_controls` and `legacy_parser_retains_supported_compatibility`. Property-test strict canonical round trips and equivalence of matcher to the segment truth table.

## 14.17 Acceptance criteria

D4 for the isolated parser and matcher, with no unresolved implementation choice for accepted bytes, matching, resource behavior or legacy compatibility. Downstream registry/role migration readiness is tracked separately.

## 14.18 Outstanding decisions

No unresolved prerequisite for adding the isolated strict APIs. Production rollout needs revised policy snapshot and compatibility decisions. No tests executed or freeze.
