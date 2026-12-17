# company-amounts-hidden-not-zero

**Authored operation contract; synthetic; NotRun.** Mode: read. [Acceptance method](../../BATCH-044-ACCEPTANCE-METHOD.md) · [Pinned source proof](../../BATCH-044-SOURCE-TRACE.md).

**Design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [ANDROID-DESIGN.md](../../../apps/flutter/android/ANDROID-DESIGN.md). **Current source reference:** [book_sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart) · [book_sync_offline_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart) · [offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart) · [amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart).

## Control fixture

**Prestate, input and action:** Company role can read scoped transaction identifiers but exact amounts are withheld by independent field policy at qualified cut.

**Qualified owner output or exact delta:** Display explicit limited visibility, no synthetic zero/balance reconciliation when amounts hidden.

**Independent witness and forbidden effect:** Observe authority field decision and sealed owner values via isolated test witness; UI/error/export must not leak withheld amounts.

## Cases

Each named control is evaluated against this operation, not copied as an executed result. Use one fresh fixture per variant and preserve this operation’s independent witness.

### B044-client-company-amounts-hidden-not-zero-01 · baseline

**Fixture variation:** Run the exact given seed through the selected admitted profile. No second fault is applied.

**Required distinction:** Observe the seed qualified outcome and exact owner delta (or explicit refusal). The independent witness must agree and the stated forbidden effect must not occur.

### B044-client-company-amounts-hidden-not-zero-02 · scope

**Fixture variation:** Change only the requested target to a structurally similar identifier in a different unauthorized scope; keep the original actor and purpose.

**Required distinction:** Before protected lookup or handoff, refuse safely. Leave the original scope state untouched, reveal no foreign object existence or metadata, and show no downstream protected call.

### B044-client-company-amounts-hidden-not-zero-03 · current-authority

**Fixture variation:** Let the otherwise admitted grant or deployment approval become stale after preparation and before the next admission/publication boundary; the input body is intact.

**Required distinction:** Prove the current authority fence stops that new action or publication. Existing authorized immutable history is unchanged; success of an older preparation is not new approval.

### B044-client-company-amounts-hidden-not-zero-04 · contract-version

**Fixture variation:** Keep right scope and context but use an unsupported required semantic version or incompatible expected generation at the operation boundary.

**Required distinction:** Explicitly refuse unsupported new action with no coerced meaning. Preserve documented old read-only compatibility where separately qualified; do not adopt candidate state or expose protected values.

### B044-client-company-amounts-hidden-not-zero-05 · same-read-pinned

**Fixture variation:** Repeat the same admitted scoped query at the same snapshot, then record a permissible later source event separately. Keep the original source cut.

**Required distinction:** Repeat yields the same qualified old-cut meaning and scope, excluding the later fact. No protected business write or reservation from either read.

### B044-client-company-amounts-hidden-not-zero-06 · changed-query

**Fixture variation:** Change a query-affecting bound, object, requested field set, or order while presenting any prior retained cursor, cache entry or source witness.

**Required distinction:** Require fresh authorized query context, not former proof misapplied to changed semantics. Refuse a stale cursor where applicable; do not widen disclosure or change owner state.

### B044-client-company-amounts-hidden-not-zero-07 · interrupt

**Fixture variation:** Stop the read or stream after qualified start but before terminal projection/coverage evidence, then resume in a fresh client at the same admitted cut if supported.

**Required distinction:** No complete marker is emitted for partial output. Resume uses the verified exact cut when declared; otherwise unavailable. No business write or hidden alternate-scope retry.

### B044-client-company-amounts-hidden-not-zero-08 · missing-proof

**Fixture variation:** Withhold required original source extent, freshness proof, current protected scope or independent authority readback used by the seed, holding presentation data constant.

**Required distinction:** Only report proven subset with explicit coverage or refuse. Never substitute zero, default authority, false negative or complete status; no effectful lookup.

### B044-client-company-amounts-hidden-not-zero-09 · carrier-roundtrip

**Fixture variation:** Represent the same seed operation across each declared compatible old/new carrier; retain exact roles and typed fields, distinguishing absent, null, zero or unknown where admitted.

**Required distinction:** Preserve rights, typed meaning, stable IDs, roles and exact values or refuse unsupported required fields. Compare independent owner interpretation, not just pretty JSON, UI format, status or byte size.

### B044-client-company-amounts-hidden-not-zero-10 · safe-observation

**Fixture variation:** Collect standard diagnosis and user-visible result under approved audience, including a synthetic sensitive marker in the restricted input and an unqualified prior-generation observation.

**Required distinction:** Retain safe correlation and separate provenance without revealing restricted input or foreign scope. Unqualified observation does not change authority, count as an independent witness, or turn NotRun into a pass.
