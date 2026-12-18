# Render baseline access and paid lock separately

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-060-BOOK-ENTITLEMENTS-HANDOFF.md) · [Source trace](../../BATCH-060-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [MONETIZATION-INTEGRATION.md](../../../rust/crates/domains/budgeting/docs/MONETIZATION-INTEGRATION.md)

**Typed input / prestate:** RecordReadDecision, PremiumExecutionDecision, LocalCut

**Decision / exact output:** Readable record and clear unavailable feature where appropriate

**Qualification and no-effect condition:** Do not turn denied execution into hidden records; no bypass of data grants

**Legacy compatibility:** Keep navigation to user-owned local records

## Acceptance cases

### B060-offline-render-baseline-access-and-paid-lock-separately-01: control

Run the exact declared operation against its scoped policy cut and independently inspect the state of its owner.

### B060-offline-render-baseline-access-and-paid-lock-separately-02: wrong-book-or-tenancy

Substitute another profile, Book, member, device or provider environment with the same displayed label. Verify no added access or disclosure.

### B060-offline-render-baseline-access-and-paid-lock-separately-03: missing-proof

Substitute a visible offer, preview, provider notice, gateway header, transport ACK or cached UI state for required owner evidence. No privilege expansion.

### B060-offline-render-baseline-access-and-paid-lock-separately-04: boundary

Probe just before and exactly at expiry or policy transition; use mismatched amount only for monetary inputs. Record optional data missing separately from denial.

### B060-offline-render-baseline-access-and-paid-lock-separately-05: replay

Replay one qualified action then change digest under the same key; no duplicate term, grant, managed operation or case.

### B060-offline-render-baseline-access-and-paid-lock-separately-06: conflicting-cuts

Process reordered cancellation, renewal, access removal and expiry as applicable; preserve published cuts and require qualified precedence.

### B060-offline-render-baseline-access-and-paid-lock-separately-07: outage

Simulate offline/owner unavailable and recovery; validate known-local access separately from unauthorized or unknown managed service.

### B060-offline-render-baseline-access-and-paid-lock-separately-08: compatibility

Capture pinned legacy DTOs and alias behavior; older labels and price previews are not commercial or entitlement authority.

### B060-offline-render-baseline-access-and-paid-lock-separately-09: non-destructive

Confirm no record deletion, encryption-key revocation, transfer, unrequested billing, or paid feature exposure due solely to an entitlement decision.
