# operational-risk-assess: calculation API compatibility

**Area:** Risk observations. **Status:** Proposed / NotRun.  
**Pinned registry:** [key and binding](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs#L195), Git blob `e654ed22a77406518cdd6a31a0729fa9aa99561d`. Named delegate: `market_risk::operational_risk_from_json`.

## Declared surface

Generic: `POST /calc/operational-risk-assess`; discovery: `GET /calculators`. Compatibility aliases: None in the checked literal published-route inventory.  
The API shapes inputs according to the [observed merger](../batch-033-transport/BODY-OBJECT-PRECEDENCE.md). The HTTP boundary and implementation of the calculator are separate sources; this contract documents the former only.

## Acceptance and authority

Pin cohort and dated model inputs, with inconclusive sample distinct from no risk. No adjudication, permission, credit instruction or financial effect inferred. Test explicit parameter units and a defined missing/zero denominator distinction; presentation scale is not ledger precision.

Compare a qualified synthetic case and expected refusal with the registered delegate under the same normalized input, named policy/version, numeric carrier and effective date. Verify exact error class and no inferred external, ledger, policy or custody effect. For each registered alias compare equivalent authorized input on the assembled API; different method names are not silently assumed interchangeable. Safe Rust only. No exact generic-route fixture was identified in the selected source files; design a scoped synthetic comparison.
