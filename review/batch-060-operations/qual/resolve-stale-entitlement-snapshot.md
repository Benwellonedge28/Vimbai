# Resolve stale entitlement snapshot

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-060-BOOK-ENTITLEMENTS-HANDOFF.md) · [Source trace](../../BATCH-060-SOURCE-TRACE.md).

**Scope and design owners:** [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md) · [SECURITY-DESIGN.md](../../../rust/crates/domains/security/SECURITY-DESIGN.md) · [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md)

**Typed input / prestate:** SnapshotId, ServerCut, DeviceCut, VersionFence

**Decision / exact output:** Stale indicator with allowed local capability subset

**Qualification and no-effect condition:** No refresh requirement for authorized essential offline records

**Legacy compatibility:** Retain prior snapshots as observations

## Acceptance cases

### B060-qual-resolve-stale-entitlement-snapshot-01: control

Run the exact declared operation against its scoped policy cut and independently inspect the state of its owner.

### B060-qual-resolve-stale-entitlement-snapshot-02: wrong-book-or-tenancy

Substitute another profile, Book, member, device or provider environment with the same displayed label. Verify no added access or disclosure.

### B060-qual-resolve-stale-entitlement-snapshot-03: missing-proof

Substitute a visible offer, preview, provider notice, gateway header, transport ACK or cached UI state for required owner evidence. No privilege expansion.

### B060-qual-resolve-stale-entitlement-snapshot-04: boundary

Probe just before and exactly at expiry or policy transition; use mismatched amount only for monetary inputs. Record optional data missing separately from denial.

### B060-qual-resolve-stale-entitlement-snapshot-05: replay

Replay one qualified action then change digest under the same key; no duplicate term, grant, managed operation or case.

### B060-qual-resolve-stale-entitlement-snapshot-06: conflicting-cuts

Process reordered cancellation, renewal, access removal and expiry as applicable; preserve published cuts and require qualified precedence.

### B060-qual-resolve-stale-entitlement-snapshot-07: outage

Simulate offline/owner unavailable and recovery; validate known-local access separately from unauthorized or unknown managed service.

### B060-qual-resolve-stale-entitlement-snapshot-08: compatibility

Capture pinned legacy DTOs and alias behavior; older labels and price previews are not commercial or entitlement authority.

### B060-qual-resolve-stale-entitlement-snapshot-09: non-destructive

Confirm no record deletion, encryption-key revocation, transfer, unrequested billing, or paid feature exposure due solely to an entitlement decision.
