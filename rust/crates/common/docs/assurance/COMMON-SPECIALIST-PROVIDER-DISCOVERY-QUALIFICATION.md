# Batch 221 — Specialist provider discovery and legacy mapping

Pinned repository: Benwellonedge28/Vimbai, commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`.

Fresh evidence: complete recursive Common tree (50 entries), full src/lib.rs (blob 73ad8040a697df04af553b24bb660f5b624d1a4a), Cargo.toml (blob e18af7884027933ae32f74721af173324037c3f8). Sixteen specialist directories each contain a design document only. Thirteen source files including lib.rs; twelve declared public modules. Manifest identifies vimbai_common with serde, serde_json and bigdecimal workspace dependencies. No specialist implementation in this subtree established. Other repository locations not searched in this batch.

lib.rs exports Money and MoneyError and service_id; py_round/py_round2 and py_float_repr are legacy float compatibility surfaces, not exact monetary authority. favorable_adverse maps zero to Adverse; do not generalize to all variance policies. with_id is a JSON helper, not durable receipt evidence. secret_from_environment/secret_from are legacy secret lookup helpers, not specialist identity or security authority. Preserve existing behavior until separately approved migration. No new dependency edges.

## Specialist candidate routing

Candidates below are based on tree filenames and existing archive contracts, not fresh inspection of their function bodies. They are not admitted provider bindings. All 126 existing routes remain controlling.

### currency

Contracts: FC-440, FC-441, FC-442. Candidate existing source: `currencies.rs, iso_currencies.rs, money.rs, fx.rs`. Preserve currency identity and Money; qualify denomination editions and FX separately. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### financial_instruments

Contracts: FC-443, FC-444, FC-445. Candidate existing source: `money.rs`. Exact monetary primitive only; payoff implementation unverified. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### units

Contracts: FC-446, FC-447, FC-448. Candidate existing source: `numbers.rs`. Numeric candidate only; dimensional algebra unverified. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### commodities

Contracts: FC-449, FC-450, FC-451. Candidate existing source: `ids.rs, numbers.rs`. Identity and numeric candidates only; commodity semantics unverified. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### jurisdiction

Contracts: FC-452, FC-453, FC-454. Candidate existing source: `ids.rs, dates.rs`. Identity and temporal candidates only; authority semantics unverified. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### calendar

Contracts: FC-455, FC-456, FC-457. Candidate existing source: `dates.rs, clock.rs`. Preserve civil date helpers; qualify convention and historical calendar semantics. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### classification

Contracts: FC-458, FC-459, FC-460. Candidate existing source: `ids.rs`. Identity candidate only; classification semantics unverified. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### standards

Contracts: FC-461, FC-462, FC-463. Candidate existing source: `ids.rs, dates.rs`. Identity and temporal candidates only; edition applicability unverified. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### market_data

Contracts: FC-464, FC-465, FC-466. Candidate existing source: `fx.rs`. FX is a candidate consumer/provider seam, not proof of general market-data coverage. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### valuation

Contracts: FC-467, FC-468, FC-469. Candidate existing source: `money.rs, fx.rs`. Consume exact amounts and qualified FX; no inferred valuation model. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### financial_math

Contracts: FC-470, FC-471, FC-472. Candidate existing source: `money.rs, numbers.rs, lib.rs`. Reuse exact arithmetic; isolate float parity helpers from exact financial commitments. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### actuarial

Contracts: FC-473, FC-474, FC-475. Candidate existing source: `normal.rs, numbers.rs`. Numerical candidates only; no inferred actuarial model. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### economic_events

Contracts: FC-476, FC-477, FC-478. Candidate existing source: `ids.rs, dates.rs, ledger.rs`. Inspect legacy ledger boundary before reuse; no posting authority transfer. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### contracts

Contracts: FC-479, FC-480, FC-481. Candidate existing source: `ids.rs, dates.rs, money.rs`. Primitive candidates only; contract lifecycle unverified. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### statistics

Contracts: FC-482, FC-483, FC-484. Candidate existing source: `normal.rs, numbers.rs`. Qualify numerical approximation and domain bounds; no exact-money claims. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

### internationalisation

Contracts: FC-485, FC-486, FC-487. Candidate existing source: `currencies.rs, iso_currencies.rs, dates.rs, document_money.rs`. Reference existing data and formatting helpers; do not infer locale coverage. Admission remains open: inspect actual symbols and callers, compare semantics and failure modes, prove compatibility and execute existing registered tests before approval.

## Gate disposition

All 48 specialist contract references retained. No new contracts, architecture changes, Accounting or Ledger Core changes, source edits or executed Rust tests. D4 remains pending. Next: qualify actual candidate symbols and cross-repository consumers at the pinned baseline; distinguish reusable primitives from specialist gaps.
