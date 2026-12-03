#!/usr/bin/env bash
# Read-only activation probes for the ADRs promoted on 2026-12-02.
# Run inside the running agentbox container; prints no secret values.
#   bash docs/estate-closeout/2026-12-02/probe.sh > activation-output.txt
set -u
p() { echo; echo "### $1"; }
run() { echo "\$ $*"; timeout 25 bash -c "$*" 2>&1 | sed 's/^/  /' | head -${N:-8}; }
SV() { supervisorctl status "$@" 2>&1 | awk '{print $1, $2, $3, $4}'; }

p "image"
run "docker inspect agentbox -f '{{.Image}} started={{.State.StartedAt}}'"
run "cat /proc/1/cmdline | tr '\\0' ' ' | cut -c1-160"

p ADR-2031
run "agentbox-manifest toml-string --manifest /etc/agentbox.toml --path consultants.antigravity.model"
run "pgrep -af '^agy ' | grep -oE -- '--model [^ ]+' | head -1"

p ADR-2034
run "supervisorctl status agentbox-hook-drain agentbox-mcp-hub teammate-gc | awk '{print \$1,\$2}'"
run "curl -fs http://127.0.0.1:9720/health | head -c 200; echo"
run "ls -l --time-style=+%FT%R /run/agentbox/hooks | tail -3; ls /run/agentbox/mcp-hub.json /run/agentbox/teammate-gc.json"

p ADR-2081
run "ls -l --time-style=+%FT%R ~/workspace/.agentbox/dream/dream-last-night.json 2>/dev/null || find ~/workspace -maxdepth 4 -name dream-last-night.json -printf '%TY-%Tm-%TdT%TH:%TM %p\n' 2>/dev/null | head -2"
run "pgrep -af 'dream-engine --loop' | cut -c1-120"
run "strings \$(readlink -f \$(command -v dream-engine)) | grep -cE 'bash -o pipefail -c|carries no candidate patch'"

p ADR-2092
run "ls -l ~/.claude/agents | awk '/->/ {print \$9, \$11}' | head -14"

p ADR-2097
run "for port in 3450 3451; do curl -fs http://127.0.0.1:\$port/tip | cut -c1-40; done"
run "grep -A1 '^\\[payments.sidestr\\]' /etc/agentbox.toml"
run "grep -c 'sidestr' /opt/agentbox/management-api/lib/pay402.js"

p ADR-2107
run "vault --version"
run "grep -ciE 'ontology|vault' ~/.mcp.json ~/workspace/.mcp.json 2>/dev/null"

p ADR-2114
run "ls -d ~/workspace/dream-artefacts/2026-12-0*/source.json ~/workspace/dream-artefacts/2026-12-0*/*/source.json 2>/dev/null | head -4"
run "git -C ~/workspace/dream-artefacts log -3 --format='%h %cI %s' | cut -c1-110"

p ADR-2121
run "factrail --version; readlink -f /opt/agentbox/bin/factrail | cut -c1-90"
run "jq -r '.plugins | keys[]' ~/.claude/plugins/installed_plugins.json | grep -E 'factrail|jev-compaction'"
run "ls -l --time-style=+%FT%R ~/.local/share/factrail/decisions/ | tail -2"

p ADR-2129
run "bash /opt/agentbox/skills/ontology-augment/scripts/ontology-augment.sh search zzqqxxnothing 2>&1 | grep -oE '\"(grounding|degraded)\": *[a-z\"]+' | head -3"


p ADR-2135
run "jq -r '.plugins | keys[]' ~/.claude/plugins/installed_plugins.json | grep jev-checkpoints; jq -r '.enabledPlugins | to_entries[] | select(.key|test(\"jev-checkpoints\")) | \"\\(.key)=\\(.value)\"' ~/.claude/settings.json"
run "claude --version; echo FUNCTION_HOOKS=\${CLAUDE_CODE_ENABLE_FUNCTION_HOOKS:-unset}"
run "ls -lt --time-style=+%FT%R ~/.claude/jev-checkpoints/ 2>/dev/null | sed -n 2,3p || find ~/.claude -maxdepth 3 -name 'shadow-*.jsonl' -newermt '-1 day' | head -2"

p ADR-2138
run "pgrep -af 'target-gc' | cut -c1-120"

p ADR-2139
run "supervisorctl status system-one-proxy | awk '{print \$1,\$2}'"
run "curl -fs http://127.0.0.1:8094/health; echo"
run "curl -fs http://127.0.0.1:8094/v1/backend | jq -c '{active, projected_at}' 2>/dev/null"

p ADR-2154
run "pele-render --version 2>&1 | head -1; printf 'graph TD\\n  A-->B\\n' > /tmp/adr2154.mmd && pele-render --check /tmp/adr2154.mmd; rm -f /tmp/adr2154.mmd"
run "mmdc --help 2>&1 | head -2"

p ADR-2155
run "env | grep -E '^AGENTBOX_(JEV_[A-Z_]*LOCAL_ONLY|SYSTEM_ONE_BACKEND[A-Z_]*)=' | sort"

p ADR-2165
run "visioncraft --version"
run "agentbox-manifest visioncraft-source-check 2>&1 | tail -1"

p ADR-2177
run "supervisorctl status supersplat | awk '{print \$1,\$2}'"
run "curl -s -o /dev/null -w 'editor %{http_code}\\n' http://127.0.0.1:8795/editor/index.html"
run "splat-transform --version 2>&1 | head -1"

p ADR-2192
run "agentbox-manifest toml-string --manifest /etc/agentbox.toml --path skills.routing.scope"
run "jq -r '.hooks.UserPromptSubmit[]?.hooks[]?.command' ~/.claude/settings.json | grep -oE 'AGENTBOX_SKILL_ROUTE_SCOPE=[a-z]+' | head -1"
run "tail -1 ~/.claude/skill-route.jsonl | jq -c '{ts, scope, candidates, deduped}' 2>/dev/null"

p ADR-2193
run "cat /proc/1/cmdline | tr '\\0' ' ' | grep -oE 'python3[^ ]* -s -m supervisor.supervisord'"
run "head -3 \$(command -v supervisord) | tail -2 | cut -c1-140"

p ADR-2195
run "grep -nE '^cad(_print)? *=' /etc/agentbox.toml; supervisorctl status cad-engine | awk '{print \$1,\$2}'"
run "curl -s -w ' %{http_code}' http://127.0.0.1:3245/ | cut -c1-80"
run "ls -d /opt/agentbox/skills/cad* | wc -l"

p ADR-2196
run "for t in semgrep gitleaks trivy jj manim bun pngquant gdalinfo trunk cargo-leptos leptosfmt rust-analyzer arnis; do command -v \$t >/dev/null && echo -n \"\$t \" || echo -n \"MISSING:\$t \"; done; echo"
run "python3 -c 'import torch; print(torch.__version__)'"

p ADR-2215
run "ps -eo args | grep -oE '^(codex --dangerously-bypass-approvals-and-sandbox|agy --dangerously-skip-permissions|opencode --standalone --auto)' | sort -u"

p ADR-2217
run "grep -c 'guard' /opt/agentbox/scripts/adr-index-gen.js"
run "cd ~/workspace/project/agentbox && node /opt/agentbox/scripts/adr-index-gen.js docs/adr --check 2>&1 | tail -1"

p ADR-2226
run "for f in config/hooks/transcript-repair.cjs config/hooks/lib/transcript-repair.cjs; do echo \"\$f \$(git -C ~/workspace/project/agentbox hash-object /opt/agentbox/\$f) \$(git -C ~/workspace/project/agentbox rev-parse 0fd2b5c6c:\$f)\"; done"
run "jq -r '.hooks | to_entries[] | select(.value|tostring|test(\"transcript-repair\")) | .key' ~/.claude/settings.json"
run "tail -2 ~/.claude/transcript-repair/hook.log | cut -c1-160"
