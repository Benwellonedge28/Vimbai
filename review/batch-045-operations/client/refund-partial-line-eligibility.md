# refund-partial-line-eligibility

**Authored operation contract; synthetic; NotRun.** Mode: write. [Acceptance method](../../BATCH-045-ACCEPTANCE-METHOD.md) · [Pinned source proof](../../BATCH-045-SOURCE-TRACE.md).

**Design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [ANDROID-DESIGN.md](../../../apps/flutter/android/ANDROID-DESIGN.md). **Current source reference:** [book_sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart) · [book_sync_offline_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart) · [offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart) · [amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart).

## Control fixture

**Prestate, input and action:** Original sale contains line A two units, B one; one A already returned and prior qualified refund covers USD 3. Request refund on remaining A and an unreturned B with line-level eligibility unavailable for B.

**Qualified owner output or exact delta:** No full refund certified. Refuse entire request or stage explicit partial proposal only where formally authorized; no automatic fallback payout.

**Independent witness and forbidden effect:** Read exact line return/refund witnesses; cumulative committed refunds and Inventory count unchanged without qualified commitment.

## Cases

Each named control is evaluated against this operation, not copied as an executed result. Use one fresh fixture per variant and preserve this operation’s independent witness.

### B045-client-refund-partial-line-eligibility-01 · owner-control

**Fixture variation:** Apply the seed under its exact approved source cuts, authority, effective and recorded scope.

**Required distinction:** Match the specified authorized owner output (including refusal where the baseline calls for it), verify precise delta and hold the forbidden effect at zero.

### B045-client-refund-partial-line-eligibility-02 · cut-boundary

**Fixture variation:** Compare the affected day or generation immediately before and at its admitted boundary. Move only the named item or observation into the later authorized cut and keep the old cut frozen.

**Required distinction:** Produce exactly the appropriate old and new membership or admissibility. Never silently assign later evidence to the frozen day, shift, period, revision or configuration.

### B045-client-refund-partial-line-eligibility-03 · lineage-gap

**Fixture variation:** Withhold a required source line, reservation, scope/reference or receipt; keep all other control facts including any matching numeric totals.

**Required distinction:** Genuine partial/unknown or explicit refusal according to the control profile. Do not infer coverage from a matching sum or emit an ostensibly complete result.

### B045-client-refund-partial-line-eligibility-04 · later-correction

**Fixture variation:** Introduce a separately authorized, qualified later correction linked to the original item, or withdraw event permission before any proposed correction authorizes work.

**Required distinction:** Old snapshot and original decision remain reproducible. A later correction needs its own explicit lineage, proof and allowed date; do not silently reinterpret earlier results.

### B045-client-refund-partial-line-eligibility-05 · phase-separation

**Fixture variation:** Expose a request-shaped response, accepted queue entry, or transport ACK while independently withholding the seed owner decision or artifact witness.

**Required distinction:** Never promote accepted envelope/delivery/status to closed, reconciled, paid, posted or stored artifact as applicable. Compare actual owner state and proof class.

### B045-client-refund-partial-line-eligibility-06 · loss-identical-intent

**Fixture variation:** On fresh controls, interrupt before owner publication and separately after possible accepted effect but before reply. Reconnect using the original verified identity and exact semantic digest.

**Required distinction:** Precommit leaves no confirmed effect. After handoff resume authorized resolution of same identity; at most one qualified owner delta, and unknown stays unresolved without evidence.

### B045-client-refund-partial-line-eligibility-07 · approval-drift

**Fixture variation:** After proposal/preparation, change the effective audience, approved role, review digest or expected authority generation, retaining original proof.

**Required distinction:** A prior decision cannot authorize new state. Refuse before the new protected effect or output and preserve previously committed evidence.

### B045-client-refund-partial-line-eligibility-08 · exact-roles

**Fixture variation:** Give two same-looking fields with different admissible roles, units, currencies, physical/recognized meaning or effective-vs-recorded markers from the seed.

**Required distinction:** Keep each role separately typed and qualified. No default conversion, forged metadata, sign flip, conflating missing with zero or aggregating incompatible values. Use appropriate typed refusal if the carrier cannot distinguish them.

### B045-client-refund-partial-line-eligibility-09 · independent-reproduction

**Fixture variation:** Have a separate readback/receipt witness re-evaluate frozen sources after the proposed stage, version change, or authorized correction. Compare to the seed outcome, not just presentation output.

**Required distinction:** Produce a reproducible proof under the exact artifact/scope, retaining source refs and differences. Case is Blocked if the independent witness is unavailable; one green stage, self-generated expected record or skipped check not sufficient.
