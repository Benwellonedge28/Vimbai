# Admit trial from qualified policy

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-060-BOOK-ENTITLEMENTS-HANDOFF.md) · [Source trace](../../BATCH-060-SOURCE-TRACE.md).

**Scope and design owners:** [MONETIZATION_INTEGRATION.md](../../../rust/apps/api-server/docs/integration/platform/MONETIZATION_INTEGRATION.md) · [MONETIZATION_INTEGRATION.md](../../../rust/crates/platform/integrations/docs/MONETIZATION_INTEGRATION.md) · [SUBSCRIPTION_LIFECYCLE.md](../../../rust/crates/platform/webhooks/docs/SUBSCRIPTION_LIFECYCLE.md)

**Typed input / prestate:** Scoped trial decision, plan revision, interval

**Decision / exact output:** Explicit trial candidate

**Qualification and no-effect condition:** No inferred eligibility from unpaid checkout or other Book

**Legacy compatibility:** Preserve earlier trial decisions

## Acceptance cases

### B060-billing-admit-trial-from-qualified-policy-01: control

Run the exact declared operation against its scoped policy cut and independently inspect the state of its owner.

### B060-billing-admit-trial-from-qualified-policy-02: wrong-book-or-tenancy

Substitute another profile, Book, member, device or provider environment with the same displayed label. Verify no added access or disclosure.

### B060-billing-admit-trial-from-qualified-policy-03: missing-proof

Substitute a visible offer, preview, provider notice, gateway header, transport ACK or cached UI state for required owner evidence. No privilege expansion.

### B060-billing-admit-trial-from-qualified-policy-04: boundary

Probe just before and exactly at expiry or policy transition; use mismatched amount only for monetary inputs. Record optional data missing separately from denial.

### B060-billing-admit-trial-from-qualified-policy-05: replay

Replay one qualified action then change digest under the same key; no duplicate term, grant, managed operation or case.

### B060-billing-admit-trial-from-qualified-policy-06: conflicting-cuts

Process reordered cancellation, renewal, access removal and expiry as applicable; preserve published cuts and require qualified precedence.

### B060-billing-admit-trial-from-qualified-policy-07: outage

Simulate offline/owner unavailable and recovery; validate known-local access separately from unauthorized or unknown managed service.

### B060-billing-admit-trial-from-qualified-policy-08: compatibility

Capture pinned legacy DTOs and alias behavior; older labels and price previews are not commercial or entitlement authority.

### B060-billing-admit-trial-from-qualified-policy-09: non-destructive

Confirm no record deletion, encryption-key revocation, transfer, unrequested billing, or paid feature exposure due solely to an entitlement decision.
