# Currency catalogue ingestion and historical registry contract

Status: D2 candidate. Source: rust/crates/common/src/iso_currencies.rs; blob c16034b4a11abc8c199742f77ce7c98422919e23; complete source inspected at 0801fdb6807c99f985a6a8ace878cf9de42345c6.

## Authority and evidence
IsoCurrency contains static code/name/minor_units; ISO_4217 is a compiled slice; find normalizes then scans; catalogue emits currencies and count. Tests check selected scales, sorted codes and count above 150, not authoritative completeness. ZWG/ZWL are both present; the source comment about ISO status is not independently verified. This module owns catalogue ingestion and immutable reference data; currencies.rs owns monetary-unit resolution and conversion policy, Money owns arithmetic. Do not duplicate these authorities.

## Proposed data contract
CatalogueSnapshot { issuer_namespace, revision, effective_at, recorded_at, source_digest, entries, signature_evidence }; UnitDefinition { stable_unit_id, namespace, code, numeric_code: Option, names, kind, valid_from, valid_until, lifecycle, minor_unit: Option<Scale>, predecessor: Option<UnitId> }. Unit identity is independent of display code. ISO units and local units use separate namespaces; local registration cannot impersonate ISO. Unknown minor units remain unknown, not two. Historical definitions remain addressable after retirement. Redenomination is a separate explicit rational conversion event, never inferred from a code change.

## Ingestion algorithm
Read bounded input from approved local source; verify digest, provenance and signature where available under deployment trust policy. Parse strict schema; reject duplicate identities, overlapping effective intervals for the same namespace/code, invalid scales, cyclic predecessor relations and ambiguous aliases. Build immutable indexed snapshot; compare with prior revision, produce reviewable diff; authorize activation, atomically publish revision and audit receipt. On failure retain previous verified snapshot and report stale state. Do not accept remote updates implicitly. Resolve by namespace, code, effective date and pinned revision; ambiguous or absent resolution returns typed error. Pagination binds revision and cursor; deterministic ordering by namespace/code/effective date. Keep historical snapshots referenced by records.

## Integration and resilience
currency resolution returns immutable definition reference; posting binds unit ID, definition revision and quantization policy. Display names localized separately. Export includes referenced definitions and provenance; import verifies conflicts before activation. Offline operation uses locally approved snapshots, no central service. Catalogue updates cannot rewrite existing balances. Per-deployment resource budgets bound bytes, rows and validation work; no arbitrary global currency count. Use Safe Rust, no secret material; protect registry writes with scoped administrative authorization and audit. Read-only public catalogue projection excludes private local unit metadata unless authorized. Legacy catalogue is a bootstrap candidate, not proof of current ISO completeness; migrate each code with explicit historical mapping and quarantine ambiguity.

## Acceptance criteria
1. Duplicate or overlapping definitions rejected atomically.
2. Unknown scale never defaults to two.
3. Retired unit resolves for historical date but not new posting without policy.
4. Same code in two namespaces remains distinct.
5. Redenomination preserves old records and explicit conversion evidence.
6. Invalid signature/digest leaves active snapshot unchanged.
7. Concurrent readers see one complete revision.
8. Offline restore reproduces historical lookup.
9. Pagination has no duplicates or omissions within snapshot.
10. Large catalogue and malformed inputs respect configurable budgets.

Freeze requires authoritative dataset licensing/provenance review, consumer and schema reconciliation, nested instructions and tests. No external catalogue verification or runtime tests performed.
