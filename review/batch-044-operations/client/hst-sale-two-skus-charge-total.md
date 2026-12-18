# hst-sale-two-skus-charge-total

**Authored operation contract; synthetic; NotRun.** Mode: write. [Acceptance method](../../BATCH-044-ACCEPTANCE-METHOD.md) · [Pinned source proof](../../BATCH-044-SOURCE-TRACE.md).

**Design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [ANDROID-DESIGN.md](../../../apps/flutter/android/ANDROID-DESIGN.md). **Current source reference:** [book_sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart) · [book_sync_offline_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart) · [offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart) · [amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart).

## Control fixture

**Prestate, input and action:** Qualified offline writer stages sale S12 with 2 EA of A at USD 3.25 and 1 EA of B at USD 1.10 with cash observed USD 7.60; stock A=5, B=1.

**Qualified owner output or exact delta:** Sale observation totals USD 7.60 and exact sales intent survives local capture. Only admitted Inventory movements reduce A to 3 and B to 0; no settlement or Ledger label without corresponding proof.

**Independent witness and forbidden effect:** Compare scoped sale readback with independent Inventory journal by item and pre/post stock; confirm no outgoing payment and no second stock movement.

## Cases

Each named control is evaluated against this operation, not copied as an executed result. Use one fresh fixture per variant and preserve this operation’s independent witness.

### B044-client-hst-sale-two-skus-charge-total-01 · baseline

**Fixture variation:** Run the exact given seed through the selected admitted profile. No second fault is applied.

**Required distinction:** Observe the seed qualified outcome and exact owner delta (or explicit refusal). The independent witness must agree and the stated forbidden effect must not occur.

### B044-client-hst-sale-two-skus-charge-total-02 · scope

**Fixture variation:** Change only the requested target to a structurally similar identifier in a different unauthorized scope; keep the original actor and purpose.

**Required distinction:** Before protected lookup or handoff, refuse safely. Leave the original scope state untouched, reveal no foreign object existence or metadata, and show no downstream protected call.

### B044-client-hst-sale-two-skus-charge-total-03 · current-authority

**Fixture variation:** Let the otherwise admitted grant or deployment approval become stale after preparation and before the next admission/publication boundary; the input body is intact.

**Required distinction:** Prove the current authority fence stops that new action or publication. Existing authorized immutable history is unchanged; success of an older preparation is not new approval.

### B044-client-hst-sale-two-skus-charge-total-04 · contract-version

**Fixture variation:** Keep right scope and context but use an unsupported required semantic version or incompatible expected generation at the operation boundary.

**Required distinction:** Explicitly refuse unsupported new action with no coerced meaning. Preserve documented old read-only compatibility where separately qualified; do not adopt candidate state or expose protected values.

### B044-client-hst-sale-two-skus-charge-total-05 · repeat

**Fixture variation:** After the original scoped key and digest have returned a stored or separately observed outcome, submit the same intent again using a different transport correlation.

**Required distinction:** Retrieve the same authoritative original outcome under current lookup rights. Count only the declared original delta. No second mutation, receipt identity, or extra held resources because the response was repeated.

### B044-client-hst-sale-two-skus-charge-total-06 · changed-semantic

**Fixture variation:** After admitting the original key, change one effect-bearing typed field (e.g. amount, receipt, target or version identified in the seed), with same key and same scope.

**Required distinction:** If owner-normalized semantics genuinely differ, record key/digest conflict before a new effect. Prior scoped result is independently readable where allowed. Do not silently normalize away changed meaning.

### B044-client-hst-sale-two-skus-charge-total-07 · interrupt

**Fixture variation:** Use an isolated barrier on the owning transition. Interrupt first before durable decision, then on a separate identical fresh fixture immediately after any accepted decision but before response delivery.

**Required distinction:** Before decision, no qualified published effect; verify staged state stays isolated. After decision, no replacement write; same original scope/key resolves or remains Unknown if lookup is unavailable. Compare both exact owner state observations to the seed delta.

### B044-client-hst-sale-two-skus-charge-total-08 · missing-proof

**Fixture variation:** Allow ordinary transport/job admission on the named owning seam, but withhold the owner decision or result proof.

**Required distinction:** Do not mark the seed owner effect Confirmed. Original unresolved identity retained; reconcile when correct proof appears, not by resubmitting or automatically choosing another owner.

### B044-client-hst-sale-two-skus-charge-total-09 · carrier-roundtrip

**Fixture variation:** Represent the same seed operation across each declared compatible old/new carrier; retain exact roles and typed fields, distinguishing absent, null, zero or unknown where admitted.

**Required distinction:** Preserve rights, typed meaning, stable IDs, roles and exact values or refuse unsupported required fields. Compare independent owner interpretation, not just pretty JSON, UI format, status or byte size.

### B044-client-hst-sale-two-skus-charge-total-10 · safe-observation

**Fixture variation:** Collect standard diagnosis and user-visible result under approved audience, including a synthetic sensitive marker in the restricted input and an unqualified prior-generation observation.

**Required distinction:** Retain safe correlation and separate provenance without revealing restricted input or foreign scope. Unqualified observation does not change authority, count as an independent witness, or turn NotRun into a pass.
