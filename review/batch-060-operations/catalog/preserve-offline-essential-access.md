# Preserve offline essential access

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-060-BOOK-ENTITLEMENTS-HANDOFF.md) · [Source trace](../../BATCH-060-SOURCE-TRACE.md).

**Scope and design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [SUBSCRIPTIONS.md](../../../rust/apps/api-server/docs/SUBSCRIPTIONS.md) · [MONETIZATION_INTEGRATION.md](../../../gateway/go/docs/integration/MONETIZATION_INTEGRATION.md)

**Typed input / prestate:** PersonalBasicRev, LocalRecordScope

**Decision / exact output:** Eligible offline baseline

**Qualification and no-effect condition:** No provider liveness required for owned local data

**Legacy compatibility:** Historical Book data intact

## Acceptance cases

### B060-catalog-preserve-offline-essential-access-01: control

Run the exact declared operation against its scoped policy cut and independently inspect the state of its owner.

### B060-catalog-preserve-offline-essential-access-02: wrong-book-or-tenancy

Substitute another profile, Book, member, device or provider environment with the same displayed label. Verify no added access or disclosure.

### B060-catalog-preserve-offline-essential-access-03: missing-proof

Substitute a visible offer, preview, provider notice, gateway header, transport ACK or cached UI state for required owner evidence. No privilege expansion.

### B060-catalog-preserve-offline-essential-access-04: boundary

Probe just before and exactly at expiry or policy transition; use mismatched amount only for monetary inputs. Record optional data missing separately from denial.

### B060-catalog-preserve-offline-essential-access-05: replay

Replay one qualified action then change digest under the same key; no duplicate term, grant, managed operation or case.

### B060-catalog-preserve-offline-essential-access-06: conflicting-cuts

Process reordered cancellation, renewal, access removal and expiry as applicable; preserve published cuts and require qualified precedence.

### B060-catalog-preserve-offline-essential-access-07: outage

Simulate offline/owner unavailable and recovery; validate known-local access separately from unauthorized or unknown managed service.

### B060-catalog-preserve-offline-essential-access-08: compatibility

Capture pinned legacy DTOs and alias behavior; older labels and price previews are not commercial or entitlement authority.

### B060-catalog-preserve-offline-essential-access-09: non-destructive

Confirm no record deletion, encryption-key revocation, transfer, unrequested billing, or paid feature exposure due solely to an entitlement decision.
