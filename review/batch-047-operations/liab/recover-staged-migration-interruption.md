# Recover staged migration interruption

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-047-PORTABLE-BOOK-HANDOFF.md) · [Source trace](../../BATCH-047-SOURCE-TRACE.md).

**Scope and design owners:** [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md)

**Typed input / prestate:** Operation ID, C1 digest, stage marker

**Decision / exact output:** Resume original staged transaction or isolate incomplete target

**Qualification and no-effect condition:** No active target until stages qualify and source is fenced

**Legacy compatibility:** Retain prior successful migration evidence separately

## Acceptance cases

### B047-liab-recover-staged-migration-interruption-01: operation-control

Use exact specified input and inspect result, no-effect rule and compatibility with independent owner readback.

### B047-liab-recover-staged-migration-interruption-02: old-profile

Load a supported historical profile with equivalent facts. Verify its compatibility promise or explicit unqualification while keeping retained IDs and bytes.

### B047-liab-recover-staged-migration-interruption-03: lost-boundary

Stop before operation publication, separately after possible durable publication but before response, then examine saved stage or original receipt. No automatic promotion or repeated effect from ambiguous transport.

### B047-liab-recover-staged-migration-interruption-04: coverage-gap

Withhold the decisive section, typed identity or owner witness while preserving other facts and counts when possible. Report the actual gap and block false completeness.

### B047-liab-recover-staged-migration-interruption-05: scope-change

Substitute a valid but different Book, target device, legal entity, purpose or audience in the operation’s authority context. Do not borrow the original activation, disclosure or effect.

### B047-liab-recover-staged-migration-interruption-06: post-cut

Move the decisive observation, revision or provisional data after the sealed cut and preserve original bytes. Only an eligible later linked action can include it.

### B047-liab-recover-staged-migration-interruption-07: stale-incumbent

Advance the current admission, supported policy or writer generation before acting. Cannot promote or mutate using stale proof; a historical read remains tied to its cut.

### B047-liab-recover-staged-migration-interruption-08: same-ID-different-content

Supply the same reference or semantic identity with a non-equivalent value or bytes. For writes reject or leave unresolved per owner; for reads do not conflate values or silently replace original retained evidence.

### B047-liab-recover-staged-migration-interruption-09: independent-restore-readback

At the applicable stage restart from isolated stored inputs and independently check original outcome, exact data and forbidden side effects. Missing executable witness remains Blocked rather than success from labels.
