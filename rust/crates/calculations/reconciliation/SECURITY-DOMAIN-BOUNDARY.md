# Security boundary — Revision 71
Source: rust/crates/domains/security/SECURITY-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 44,240 characters; selected passages reviewed. Security requires deterministic evaluation of applicable policies and approved conflict combining. R5 permits domain dependencies on calculations but does not transfer policy ownership.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Numerical evidence | Statistics owns generic probability; Risk owns financial risk methodology | Missing score is unavailable, not zero; no access decision |
| Threshold comparison | Pure numeric comparison only; Security supplies policy and combining semantics | Equality boundary explicit; no default clearance or permission |
| Arithmetic integrity | Common checked numeric primitives | Overflow returns typed error; no wrapped monetary result |
| Division and dimensions | Common numeric and Units contracts | Zero denominator undefined; incompatible units rejected |
| Iterative algorithms | Existing numerical owner; Runtime supplies execution budget | Exhaustion returns nonconvergence or cancellation, never fabricated success |
| Reproducibility | Calculations owns numerical contract | Identical inputs, algorithm version and precision reproduce result under documented contract |
| Diagnostics | Typed numerical errors; Security owns privacy policy | No raw sensitive inputs in default errors; no policy evaluation |
| Cryptographic integrity | Existing cryptographic authority, not Calculations | Numerical result is not proof of authenticity; no custom crypto |

No Security calculations package. No authentication, access decisions, policy combining, clearance, key custody or ledger integrity implementation. Preserve existing financial risk algorithms until equivalence and consumer migration verified. Resource safeguards must not silently truncate results. OVL-116 and OVL-210 remain open. Common, Domains and Ledger Core unchanged.
