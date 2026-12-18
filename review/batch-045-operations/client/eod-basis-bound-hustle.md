# eod-basis-bound-hustle

**Authored operation contract; synthetic; NotRun.** Mode: read. [Acceptance method](../../BATCH-045-ACCEPTANCE-METHOD.md) · [Pinned source proof](../../BATCH-045-SOURCE-TRACE.md).

**Design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [ANDROID-DESIGN.md](../../../apps/flutter/android/ANDROID-DESIGN.md). **Current source reference:** [book_sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart) · [book_sync_offline_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart) · [offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart) · [amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart).

## Control fixture

**Prestate, input and action:** Hustle S0 reports USD 20 qualifying classified sales, USD 8 qualifying cost of sales, USD 2 qualifying operating expense at common cut K; a USD 6 cash observation has no classification.

**Qualified owner output or exact delta:** Show sales 20, cost 8, expense 2 and qualified result 10 only if report owner proves those components complete for K; separately label cash observation.

**Independent witness and forbidden effect:** Read three distinct qualified components and report basis; unclassified USD 6 is not added to profit and no posting occurs.

## Cases

Each named control is evaluated against this operation, not copied as an executed result. Use one fresh fixture per variant and preserve this operation’s independent witness.

### B045-client-eod-basis-bound-hustle-01 · owner-control

**Fixture variation:** Apply the seed under its exact approved source cuts, authority, effective and recorded scope.

**Required distinction:** Match the specified authorized owner output (including refusal where the baseline calls for it), verify precise delta and hold the forbidden effect at zero.

### B045-client-eod-basis-bound-hustle-02 · cut-boundary

**Fixture variation:** Compare the affected day or generation immediately before and at its admitted boundary. Move only the named item or observation into the later authorized cut and keep the old cut frozen.

**Required distinction:** Produce exactly the appropriate old and new membership or admissibility. Never silently assign later evidence to the frozen day, shift, period, revision or configuration.

### B045-client-eod-basis-bound-hustle-03 · lineage-gap

**Fixture variation:** Withhold a required source line, reservation, scope/reference or receipt; keep all other control facts including any matching numeric totals.

**Required distinction:** Genuine partial/unknown or explicit refusal according to the control profile. Do not infer coverage from a matching sum or emit an ostensibly complete result.

### B045-client-eod-basis-bound-hustle-04 · later-correction

**Fixture variation:** Introduce a separately authorized, qualified later correction linked to the original item, or withdraw event permission before any proposed correction authorizes work.

**Required distinction:** Old snapshot and original decision remain reproducible. A later correction needs its own explicit lineage, proof and allowed date; do not silently reinterpret earlier results.

### B045-client-eod-basis-bound-hustle-05 · phase-separation

**Fixture variation:** Expose a request-shaped response, accepted queue entry, or transport ACK while independently withholding the seed owner decision or artifact witness.

**Required distinction:** Never promote accepted envelope/delivery/status to closed, reconciled, paid, posted or stored artifact as applicable. Compare actual owner state and proof class.

### B045-client-eod-basis-bound-hustle-06 · interrupted-view

**Fixture variation:** Delay or truncate the final proof while reading the exact authorized snapshot. Resume on the same cut only if the actual profile supports it.

**Required distinction:** No qualified complete marker for partial response. An authorized new read does not trigger writes, generation, close, or dispatch.

### B045-client-eod-basis-bound-hustle-07 · audience-drift

**Fixture variation:** Remove or narrow allowed disclosure after input reads but before release of the query projection. Keep already recorded evidence unchanged.

**Required distinction:** No protected values, underlying record existence or locator leaks; do not erase earlier authorized history or imply an offsetting effect.

### B045-client-eod-basis-bound-hustle-08 · exact-roles

**Fixture variation:** Give two same-looking fields with different admissible roles, units, currencies, physical/recognized meaning or effective-vs-recorded markers from the seed.

**Required distinction:** Keep each role separately typed and qualified. No default conversion, forged metadata, sign flip, conflating missing with zero or aggregating incompatible values. Use appropriate typed refusal if the carrier cannot distinguish them.

### B045-client-eod-basis-bound-hustle-09 · independent-reproduction

**Fixture variation:** Have a separate readback/receipt witness re-evaluate frozen sources after the proposed stage, version change, or authorized correction. Compare to the seed outcome, not just presentation output.

**Required distinction:** Produce a reproducible proof under the exact artifact/scope, retaining source refs and differences. Case is Blocked if the independent witness is unavailable; one green stage, self-generated expected record or skipped check not sufficient.
