# Separate provider failure from term expiry

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-060-BOOK-ENTITLEMENTS-HANDOFF.md) · [Source trace](../../BATCH-060-SOURCE-TRACE.md).

**Scope and design owners:** [subscription-model.md](../../../rust/crates/platform/events/docs/architecture/subscription-model.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [INVOICING-DESIGN.md](../../../rust/crates/domains/invoicing/INVOICING-DESIGN.md)

**Typed input / prestate:** Already verified term, provider temporarily unavailable, trusted cut before end

**Decision / exact output:** Prior evidentiary term remains valid where policy permits

**Qualification and no-effect condition:** No new unverified renewal or downgrade

**Legacy compatibility:** Keep original receipt references

## Acceptance cases

### B060-bridge-separate-provider-failure-from-term-expiry-01: control

Run the exact declared operation against its scoped policy cut and independently inspect the state of its owner.

### B060-bridge-separate-provider-failure-from-term-expiry-02: wrong-book-or-tenancy

Substitute another profile, Book, member, device or provider environment with the same displayed label. Verify no added access or disclosure.

### B060-bridge-separate-provider-failure-from-term-expiry-03: missing-proof

Substitute a visible offer, preview, provider notice, gateway header, transport ACK or cached UI state for required owner evidence. No privilege expansion.

### B060-bridge-separate-provider-failure-from-term-expiry-04: boundary

Probe just before and exactly at expiry or policy transition; use mismatched amount only for monetary inputs. Record optional data missing separately from denial.

### B060-bridge-separate-provider-failure-from-term-expiry-05: replay

Replay one qualified action then change digest under the same key; no duplicate term, grant, managed operation or case.

### B060-bridge-separate-provider-failure-from-term-expiry-06: conflicting-cuts

Process reordered cancellation, renewal, access removal and expiry as applicable; preserve published cuts and require qualified precedence.

### B060-bridge-separate-provider-failure-from-term-expiry-07: outage

Simulate offline/owner unavailable and recovery; validate known-local access separately from unauthorized or unknown managed service.

### B060-bridge-separate-provider-failure-from-term-expiry-08: compatibility

Capture pinned legacy DTOs and alias behavior; older labels and price previews are not commercial or entitlement authority.

### B060-bridge-separate-provider-failure-from-term-expiry-09: non-destructive

Confirm no record deletion, encryption-key revocation, transfer, unrequested billing, or paid feature exposure due solely to an entitlement decision.
