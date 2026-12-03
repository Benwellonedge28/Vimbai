# Currency authority — currencies.rs

Status: D2 candidate; unclaimed local design; proposed interfaces, not implemented.
Source: rust/crates/common/src/currencies.rs
Commit: 0801fdb6807c99f985a6a8ace878cf9de42345c6
Blob: 13388348dddf5744e8a45cab3c223aea784210bc
Inspection: complete source.

## Source assessment
`currency` normalizes and returns a static IsoCurrency; `decimal_places` defaults unknown codes to 2; `written` rounds; `converted` validates both codes and positive rate, returns unchanged amount for same code; `same` compares text without validation. Existing tests cover JPY, KWD, USD, ZWG, unknown codes and same-unit precision.
## Proposed contract
Common owns monetary-unit identity and quantization, not exchange-rate sourcing or Book authorization. Introduce opaque UnitId(namespace, stable_id), UnitRevision(id, revision, effective interval, display code, settlement quantum, accounting quantum, provenance), RegistrySnapshot and ValidatedUnit. Resolve(code, namespace, effective_at, snapshot) -> Result<ValidatedUnit, CurrencyError>; ambiguous aliases, unknown units and unavailable historical revisions are distinct errors. ISO data is a versioned seed, not a ceiling. Local units require explicit namespace and authorized registration; never imply legal tender status. No network needed for a pinned snapshot. Separate display formatting from posting quantization. Use Money checked arithmetic from money.rs.md; currency code alone is not an amount type. Conversion accepts a validated source/target pair and a direction-bound rate receipt; same-unit identity conversion requires no rate or exactly one, never silently ignore a contradictory rate. Return exact intermediate, quantized result, rounding residual and policy revision. Do not infer jurisdiction or currency from locale.
## Integration and migration
Review iso_currencies.rs, fx.rs, document_money.rs, ledger.rs, Book settings and wire consumers before freezing signatures. Legacy codes resolve against a recorded historical catalogue; ambiguous codes quarantine for operator review. Preserve original amount and unit metadata; never retroactively revalue posted entries. Replace fallback callers with explicit errors; display-only placeholders must not enter posting. Registry updates use authenticated provenance and atomic revision publication; existing readers pin snapshots. Tenant-defined units cannot override another namespace. Bound parsing, registry size and arithmetic by deployment budgets; reject exhaustion without partial update. No secrets or raw financial values in public errors. Safe Rust only in first-party code.
## Acceptance criteria
1. Unknown code cannot produce a posting quantum.
2. JPY and KWD seed examples resolve correctly.
3. Historical revisions remain resolvable after update.
4. Same alias in two namespaces cannot resolve ambiguously.
5. Same-unit contradictory rate is refused.
6. Conversion records exact residual and policy revision.
7. Offline pinned registry produces identical results.
8. Unauthorized registry modification fails without change.
9. Concurrent update cannot mix revisions in one posting.
10. Resource exhaustion returns typed error without mutation.

## Freeze gate
Resolve nested instructions, actual consumers, shared contracts and acceptance evidence before D4; explicit digest approval before D5. No runtime verification claimed.
