# Activation witness — 2026-12-02

Runtime evidence for the agentbox ADRs moved from `activation_status: staged` to `live` on 2026-12-02. It was captured inside the running container with the read-only probe in this directory (`probe.sh`). The output below is verbatim.

## The image

- **Image ID:** `sha256:6aae0777eb7d0992686e8aef3379e8070a24ddb800fe6e3e874cbb0768fd26e2`. The container started at 2026-12-01T10:07:09Z.
- **Contents:** match agentbox main at `0fd2b5c6c` (2026-11-30 12:17Z). The image carries no version label, so this was established by content:
  - every non-doc file changed by `0fd2b5c6c` is baked byte-identical (`git hash-object /opt/agentbox/<path>` equals the blob at that commit);
  - files changed by the two later main commits, `9588fda59` (#60, forum v2) and `e992532b2` (#61, faucet asset), are **not** baked.
- **Records with a later `verified_commit`:** several of these ADRs carry `verified_commit` `fc10fcfe6` or `9588fda5`, which are later than the image. Those later stamps are the 2026-12-01 scoped re-verifications (forum v2 relays, faucet asset). Each records that the decision's meaning did not change, and none of them touches the mechanism witnessed here.
- **How to read the promotions:** a promotion here is runtime evidence about this image. It is not a source re-verification, so `verified_commit` is left unchanged.

## Promoted

ADR-2031, 2034, 2081, 2092, 2097, 2107, 2114, 2121, 2129, 2135, 2138, 2139, 2154, 2155, 2165, 2177, 2192, 2193, 2195, 2196, 2215, 2217, 2226. Each record carries its own *Activation witness — 2026-12-02* section, which states what was observed and what is still not claimed.

## Reviewed and left staged or inactive

- **ADR-2093:** the policy is now implemented by factrail (ADR-2121, promoted). This record's own pin was superseded, not activated.
- **ADR-2131:** the cadence and the GLM triage and review legs run nightly. The audit leg has never passed its gate ("no shard passed the gate"), and the baked crontab runs `audit-codex`, not the Gemini audit the title names.
- **ADR-2133:** the reader role and the loopback-only `trust` rules are in effect on the sidecar, which corrects the record's "have not been run". The recall gate has not been re-run, so the record stays staged.
- **ADR-2134:** the manifest projects `model = "sonnet"`, `effortLevel` high and `advisorModel` opus. `~/.claude/settings.json` now reads `model: "fable"`, rewritten at 22:03 by an in-session model switch, so the boot projection of `model` cannot be witnessed until the next boot.
- **ADR-2152:** superseded by ADR-2154; set to `inactive` (`mmdc` is now the pele-render shim).
- **Not live:**
  - ComfyUI-dependent work (2163, 2175, 2224): the sidecar exited 137 on 2026-12-01 21:45Z.
  - Unbuilt toolkits (2150, 2225) and the Isaac Sim sidecar (2149).
  - ADR-2040: Xvnc listens on `0.0.0.0:5901` with `-SecurityTypes None`. The host publishes it on 127.0.0.1 only, but any container on the bridge reaches it.
- **Unknown:** 2001, 2032, 2033, 2064, 2078, 2086, 2087, 2104, 2105, 2109, 2164, 2190, 2197, 2213, 2216, 2220, 2222. They are configured or baked, but the acceptance event they name (a signed request, a journal row, a wire event, a real run) was not observed read-only.

## Probe output

```text

### image
$ docker inspect agentbox -f '{{.Image}} started={{.State.StartedAt}}'
  sha256:6aae0777eb7d0992686e8aef3379e8070a24ddb800fe6e3e874cbb0768fd26e2 started=2026-12-01T10:07:09.699875078Z
$ cat /proc/1/cmdline | tr '\0' ' ' | cut -c1-160
  /nix/store/zkvi4x0z0lx5y08cz48maj42pn1k2bjh-python3-3.12.15-env/bin/python3 -s -m supervisor.supervisord -c /etc/supervisord.conf -n 

### ADR-2031
$ agentbox-manifest toml-string --manifest /etc/agentbox.toml --path consultants.antigravity.model
  gemini-4-hydrogen
$ pgrep -af '^agy ' | grep -oE -- '--model [^ ]+' | head -1
  --model gemini-4-hydrogen

### ADR-2034
$ supervisorctl status agentbox-hook-drain agentbox-mcp-hub teammate-gc | awk '{print $1,$2}'
  agentbox-hook-drain RUNNING
  agentbox-mcp-hub RUNNING
  teammate-gc RUNNING
$ curl -fs http://127.0.0.1:9720/health | head -c 200; echo
  {"ok":true,"servers":{"consultant-antigravity":{"running":true,"requests":97,"restarts":0,"command":"sh"},"consultant-codex":{"running":true,"requests":104,"restarts":0,"command":"sh"},"consultant-dee
$ ls -l --time-style=+%FT%R /run/agentbox/hooks | tail -3; ls /run/agentbox/mcp-hub.json /run/agentbox/teammate-gc.json
  total 0
  /run/agentbox/mcp-hub.json
  /run/agentbox/teammate-gc.json

### ADR-2081
$ ls -l --time-style=+%FT%R ~/workspace/.agentbox/dream/dream-last-night.json 2>/dev/null || find ~/workspace -maxdepth 4 -name dream-last-night.json -printf '%TY-%Tm-%TdT%TH:%TM %p\n' 2>/dev/null | head -2
  2026-12-02T01:50 /home/devuser/workspace/.agentbox/dream-last-night.json
$ pgrep -af 'dream-engine --loop' | cut -c1-120
  703 /nix/store/gvy51vizz5148jv7p9824dn98waag2v6-dream-engine-0.1.0/bin/dream-engine --loop --agentbox-toml /etc/agentbox
  4028665 timeout 25 bash -c pgrep -af 'dream-engine --loop' | cut -c1-120
  4028668 bash -c pgrep -af 'dream-engine --loop' | cut -c1-120
$ strings $(readlink -f $(command -v dream-engine)) | grep -cE 'bash -o pipefail -c|carries no candidate patch'
  5

### ADR-2092
$ ls -l ~/.claude/agents | awk '/->/ {print $9, $11}' | head -14
  Explore.md /opt/agentbox/agents/Explore.md
  adr-architect.md /opt/agentbox/agents/adr-architect.md
  auto-consultant.md /opt/agentbox/agents/auto-consultant.md
  code-reviewer.md /opt/agentbox/agents/code-reviewer.md
  harness-janitor.md /opt/agentbox/agents/harness-janitor.md
  memory-curator.md /opt/agentbox/agents/memory-curator.md
  nix-image-engineer.md /opt/agentbox/agents/nix-image-engineer.md
  ontology-curator.md /opt/agentbox/agents/ontology-curator.md

### ADR-2097
$ for port in 3450 3451; do curl -fs http://127.0.0.1:$port/tip | cut -c1-40; done
  {"height":9525,"hash":"2c4c15f98e8fffa2e
  {"height":19130,"hash":"6d952c67dad2b5e3
$ grep -A1 '^\[payments.sidestr\]' /etc/agentbox.toml
  [payments.sidestr]
  enabled                 = true
$ grep -c 'sidestr' /opt/agentbox/management-api/lib/pay402.js
  44

### ADR-2107
$ vault --version
  vault 0.1.0
$ grep -ciE 'ontology|vault' ~/.mcp.json ~/workspace/.mcp.json 2>/dev/null
  /home/devuser/workspace/.mcp.json:0

### ADR-2114
$ ls -d ~/workspace/dream-artefacts/2026-12-0*/source.json ~/workspace/dream-artefacts/2026-12-0*/*/source.json 2>/dev/null | head -4
  /home/devuser/workspace/dream-artefacts/2026-12-01-prose-sanitiser/source.json
  /home/devuser/workspace/dream-artefacts/2026-12-01-vellum-markdown-editor/source.json
  /home/devuser/workspace/dream-artefacts/2026-12-01-visioncraft/source.json
  /home/devuser/workspace/dream-artefacts/2026-12-02-prose-sanitiser/source.json
$ git -C ~/workspace/dream-artefacts log -3 --format='%h %cI %s' | cut -c1-110
  4348988 2026-12-02T01:49:38Z dream night 2026-12-02: artefacts of 3 repositories
  d7d8a1b 2026-12-01T01:43:18Z dream night 2026-12-01: artefacts of 3 repositories
  c3149e2 2026-11-30T01:45:14Z dream night 2026-11-30: artefacts of 3 repositories

### ADR-2121
$ factrail --version; readlink -f /opt/agentbox/bin/factrail | cut -c1-90
  factrail 0.1.3
  /nix/store/3360f59rp6jjs3v5hwphaprh6bs78jv7-factrail-0.1.3/bin/factrail
$ jq -r '.plugins | keys[]' ~/.claude/plugins/installed_plugins.json | grep -E 'factrail|jev-compaction'
  factrail@agentbox
$ ls -l --time-style=+%FT%R ~/.local/share/factrail/decisions/ | tail -2
  -rw------- 1 devuser devuser  1521622 2026-12-01T22:41 2026-12-01.jsonl
  -rw------- 1 devuser devuser  2179790 2026-12-02T22:37 2026-12-02.jsonl

### ADR-2129
$ bash /opt/agentbox/skills/ontology-augment/scripts/ontology-augment.sh search zzqqxxnothing 2>&1 | grep -oE '"(grounding|degraded)": *[a-z"]+' | head -3
  "grounding": "silent"
  "degraded": false

### ADR-2135
$ jq -r '.plugins | keys[]' ~/.claude/plugins/installed_plugins.json | grep jev-checkpoints; jq -r '.enabledPlugins | to_entries[] | select(.key|test("jev-checkpoints")) | "\(.key)=\(.value)"' ~/.claude/settings.json
  jev-checkpoints@agentbox
  jev-checkpoints@agentbox=true
$ claude --version; echo FUNCTION_HOOKS=${CLAUDE_CODE_ENABLE_FUNCTION_HOOKS:-unset}
  2.1.332 (Claude Code)
  FUNCTION_HOOKS=1
$ ls -lt --time-style=+%FT%R ~/.claude/jev-checkpoints/ 2>/dev/null | sed -n 2,3p || find ~/.claude -maxdepth 3 -name 'shadow-*.jsonl' -newermt '-1 day' | head -2
  -rw------- 1 devuser devuser    527 2026-12-02T22:21 shadow-e4ba2337-befc-4c0e-9e64-3e315e07e06a.jsonl
  -rw------- 1 devuser devuser    264 2026-12-02T22:09 shadow-db93b46f-1f09-4eab-8ad1-6dc1510a709e.jsonl

### ADR-2138
$ pgrep -af 'target-gc' | cut -c1-120
  999 /nix/store/s5jacwnaxz0zjlqz14r9fzfgk7xx25hr-agentbox-ops-0.1.0/bin/target-gc --delete --loop --manifest /etc/agentbo
  4028964 timeout 25 bash -c pgrep -af 'target-gc' | cut -c1-120
  4028967 bash -c pgrep -af 'target-gc' | cut -c1-120

### ADR-2139
$ supervisorctl status system-one-proxy | awk '{print $1,$2}'
  system-one-proxy RUNNING
$ curl -fs http://127.0.0.1:8094/health; echo
  {"ok":true,"backend":"laya","local":true}
$ curl -fs http://127.0.0.1:8094/v1/backend | jq -c '{active, projected_at}' 2>/dev/null
  {"active":"laya","projected_at":"2026-12-01T10:07:18Z"}

### ADR-2154
$ pele-render --version 2>&1 | head -1; printf 'graph TD\n  A-->B\n' > /tmp/adr2154.mmd && pele-render --check /tmp/adr2154.mmd; rm -f /tmp/adr2154.mmd
  pele-render 1.0 (pele 1.12.0)
  pele-render: 1 diagram(s) parse cleanly
$ mmdc --help 2>&1 | head -2
  Usage: mmdc -i <input.mmd|input.md> -o <output> [options]
  

### ADR-2155
$ env | grep -E '^AGENTBOX_(JEV_[A-Z_]*LOCAL_ONLY|SYSTEM_ONE_BACKEND[A-Z_]*)=' | sort
  AGENTBOX_JEV_APPROVAL_LOCAL_ONLY=1
  AGENTBOX_JEV_CONSULT_LOCAL_ONLY=1
  AGENTBOX_JEV_DREAM_TRIAGE_LOCAL_ONLY=1
  AGENTBOX_JEV_FAILURE_LOCAL_ONLY=1
  AGENTBOX_JEV_GOVERNANCE_RUBRIC_LOCAL_ONLY=1
  AGENTBOX_JEV_HEADROOM_LOCAL_ONLY=1
  AGENTBOX_JEV_MANIFEST_LOCAL_ONLY=1
  AGENTBOX_JEV_MEMORY_LOCAL_ONLY=1

### ADR-2165
$ visioncraft --version
  visioncraft 0.3.0
$ agentbox-manifest visioncraft-source-check 2>&1 | tail -1
  VisionCraft 0.3.0 source snapshot verified (40 files, 2c6627ce01d0e68bb0f48fc55a209b2c674716f1)

### ADR-2177
$ supervisorctl status supersplat | awk '{print $1,$2}'
  supersplat RUNNING
$ curl -s -o /dev/null -w 'editor %{http_code}\n' http://127.0.0.1:8795/editor/index.html
  editor 200
$ splat-transform --version 2>&1 | head -1
  splat-transform v3.10.3 (4f90012)

### ADR-2192
$ agentbox-manifest toml-string --manifest /etc/agentbox.toml --path skills.routing.scope
  all
$ jq -r '.hooks.UserPromptSubmit[]?.hooks[]?.command' ~/.claude/settings.json | grep -oE 'AGENTBOX_SKILL_ROUTE_SCOPE=[a-z]+' | head -1
  AGENTBOX_SKILL_ROUTE_SCOPE=all
$ tail -1 ~/.claude/skill-route.jsonl | jq -c '{ts, scope, candidates, deduped}' 2>/dev/null
  {"ts":"2026-12-02T22:43:32.080Z","scope":"all","candidates":137,"deduped":1}

### ADR-2193
$ cat /proc/1/cmdline | tr '\0' ' ' | grep -oE 'python3[^ ]* -s -m supervisor.supervisord'
  python3-3.12.15-env/bin/python3 -s -m supervisor.supervisord
$ head -3 $(command -v supervisord) | tail -2 | cut -c1-140
  exec /nix/store/zkvi4x0z0lx5y08cz48maj42pn1k2bjh-python3-3.12.15-env/bin/python3 -s -m supervisor.supervisord "$@"
  

### ADR-2195
$ grep -nE '^cad(_print)? *=' /etc/agentbox.toml; supervisorctl status cad-engine | awk '{print $1,$2}'
  647:cad = true
  652:cad_print = false
  cad-engine RUNNING
$ curl -s -w ' %{http_code}' http://127.0.0.1:3245/ | cut -c1-80
  {"error":"engine token required"} 403
$ ls -d /opt/agentbox/skills/cad* | wc -l
  7

### ADR-2196
$ for t in semgrep gitleaks trivy jj manim bun pngquant gdalinfo trunk cargo-leptos leptosfmt rust-analyzer arnis; do command -v $t >/dev/null && echo -n "$t " || echo -n "MISSING:$t "; done; echo
  semgrep gitleaks trivy jj manim bun pngquant gdalinfo trunk cargo-leptos leptosfmt rust-analyzer arnis 
$ python3 -c 'import torch; print(torch.__version__)'
  2.13.0+cu130

### ADR-2215
$ ps -eo args | grep -oE '^(codex --dangerously-bypass-approvals-and-sandbox|agy --dangerously-skip-permissions|opencode --standalone --auto)' | sort -u
  agy --dangerously-skip-permissions
  codex --dangerously-bypass-approvals-and-sandbox
  opencode --standalone --auto

### ADR-2217
$ grep -c 'guard' /opt/agentbox/scripts/adr-index-gen.js
  23
$ cd ~/workspace/project/agentbox && node /opt/agentbox/scripts/adr-index-gen.js docs/adr --check 2>&1 | tail -1
  ok: 179 ADR(s) valid (--check, README neither written nor compared — use --check-index to compare)

### ADR-2226
$ for f in config/hooks/transcript-repair.cjs config/hooks/lib/transcript-repair.cjs; do echo "$f $(git -C ~/workspace/project/agentbox hash-object /opt/agentbox/$f) $(git -C ~/workspace/project/agentbox rev-parse 0fd2b5c6c:$f)"; done
  config/hooks/transcript-repair.cjs 4809f95dbdfc8217b5aaa2866c454483053f6526 4809f95dbdfc8217b5aaa2866c454483053f6526
  config/hooks/lib/transcript-repair.cjs 018d1cd7c8a449ea20251248f3e048e4f27d6cd5 018d1cd7c8a449ea20251248f3e048e4f27d6cd5
$ jq -r '.hooks | to_entries[] | select(.value|tostring|test("transcript-repair")) | .key' ~/.claude/settings.json
  Stop
  SessionEnd
  PostCompact
$ tail -2 ~/.claude/transcript-repair/hook.log | cut -c1-160
  2026-12-02T15:48:11.456Z PostCompact#1 7a4385d4-6f05-4547-be8d-35a699c1c3ba.jsonl repaired patched=96 exact=48 approx=0 remaining=0 unpatchable=0 unparsed=1
  2026-12-02T20:47:40.251Z PostCompact#1 6d396b5a-a50d-49d4-a40e-fb962596f8f1.jsonl repaired patched=28 exact=14 approx=0 remaining=0 unpatchable=0 unparsed=0
```
