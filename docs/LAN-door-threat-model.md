# LAN and container-network doors — 2026-09-07

The supported closeout profile retains relay exposure/mobile/multi-user/payment
surfaces disabled. A loopback host publish restricts host/LAN reachability; it
does not isolate listeners on the Docker bridge from sibling containers or
processes sharing UID 1000. Source identity and active endpoint observations are
separate evidence.

| Door | Admission and trust boundary | Residual / supported posture |
|---|---|---|
| AoE via NIP-98 proxy :9096 | Proxy verifies request identity; loopback AoE :9095 independently requires bearer token | Same-UID readers are not isolated from owner-only files; no per-agent confinement claim |
| Desktop VNC | Loopback host publish; wayvnc/x11vnc explicitly sanctioned as unauthenticated container listeners | Docker siblings remain trusted for this profile; no LAN publication added |
| Browser CDP / browser automation sidecar | Separate compose publications bound to `${AGENTBOX_SIDECAR_BIND:-127.0.0.1}` (loopback unless the owner sets the variable); no longer in check-ports-loopback SANCTIONED | CDP can drive authenticated browser state; a LAN bind is not an authentication mechanism |
| Voice and GUI tools | Voice stays a sanctioned publication; GUI tools (VNC, Blender/QGIS MCP) bind `${AGENTBOX_SIDECAR_BIND:-127.0.0.1}` | Endpoint-specific credentials/transport must be reviewed; AoE NIP-98 does not protect these ports |
| Home Assistant sidecar (optional, ADR-2223) | Own compose publication bound to `${HOMEASSISTANT_BIND:-127.0.0.1}` (loopback unless the owner sets the variable in `.env`); Home Assistant's own user accounts authenticate | A LAN bind exposes the Home Assistant login; bridge network only, no host networking, no device mounts; tenants are read-only and have no write path to guarded controllers |
| Nostr relay | Allowlist admission and local bridge; expose=false | Rail/LAN opening deferred until distinct publisher custody and bilateral admission receipts |
| Loom façade :8084 | Named outbound grounding service; caller trusts the selected service | Generation response is service identity, not cryptographic remote attestation; mismatched content/model refused by staged client |
| Loom raw model :8085 | Named agent-choice/benchmark egress | No automatic fallback for knowledge work; purpose restriction remains policy, not runtime isolation |

`check-ports-loopback.mjs::SANCTIONED` is the publish inventory and
`LISTENER_SANCTIONED` the internal-listener exception inventory. Passing these
checks proves conformity to those lists, not confidentiality against a hostile
sibling. Separate network namespaces/credentials or authenticated VNC/CDP are
required before selecting a hostile-sibling profile. Existing exceptions are
recorded rather than silently widened. No credentials were copied into this
document and no new listener was enabled.

## Egress doors: the prompt egress register (G-10) — 2026-10-03

The table above covers doors *into* the box and the two Loom doors out of it.
Every other route by which a prompt, code, a secret-adjacent string or a key
leaves (LAN, vendor and public internet) is catalogued in the
[prompt egress register](SECURITY-profiles.md#prompt-egress-register--2026-10-03),
rendered from `config/egress-policy.json` `.register` by
`scripts/ci/render-egress-register.js` and checked in CI. The Loom rows there
(`loom-door`, `loom-raw`) cite this document's lines 16 and 17. Routes with no
gate or no accepted-egress record carry a marker in the register; this document
does not restate them.
