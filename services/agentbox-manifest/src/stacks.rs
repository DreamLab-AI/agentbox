//! Profile-tree provisioning — the port of `scripts/provision-agent-stacks.py`.
//!
//! Runs as root at boot stage `[4/8]`. It is pure config projection: a
//! `workspace/profiles/<name>/` tree per stack with an `.env`, a `README.md`,
//! shared-mount symlinks, and (for Claude-hosted profiles) a
//! `.claude/settings.json` carrying the self-learning hook wiring.
//!
//! `STACKS` is kept as a JSON literal rather than Rust structs for one reason:
//! it is emitted verbatim into `stack-manifest.json`, so its key order is part
//! of the byte-for-byte contract, and a literal makes that order reviewable
//! against the Python at a glance.

use std::path::Path;

use serde_json::{Map, Value};

use crate::stacks_env::{as_string, ActivitySink, Env, Gates};
use crate::{jsonio, tomlval};

const STACKS_JSON: &str = include_str!("stacks.json");

/// Claude Code hook wiring for the claude-flow self-learning loop.
///
/// Every hook delegates to the baked stdin→CLI adapter, which routes through
/// the mandated ruvector-postgres backend (ADR-015). `|| true` keeps a missing
/// binary from ever breaking a session, and `session-end` binds to `SessionEnd`
/// only (never `Stop`) so per-session consolidation does not fire every turn.
///
/// Timeouts are in **seconds** — the unit Claude Code reads. They used to be
/// written in milliseconds (`10000` = 2.8 h). There is deliberately no
/// `UserPromptSubmit` → `route` hook: it cost ~4.5 s of CLI boot on every turn
/// to inject a regex agent-recommendation box, and the live skill router
/// (ADR-2091) owns per-turn routing.
fn learning_hooks(env: &Env, gates: &Gates) -> Value {
    let cmd = |action: &str, timeout: i64| {
        serde_json::json!({
            "type": "command",
            "command": format!("node {} {action} || true", env.hook_adapter),
            "timeout": timeout,
        })
    };

    let mut session_end = vec![serde_json::json!({ "hooks": [cmd("session-end", 10)] })];
    if gates.mobile_bridge {
        // Detached, like ontology-monitor: the digest may call a model, and a
        // SessionEnd hook holds every exit and /clear until it returns. The
        // payload is stashed to a temp file so the setsid child can read it
        // after this shell has exited; the child deletes it when done.
        session_end.push(serde_json::json!({ "hooks": [{
            "type": "command",
            "command": format!(
                r#"sh -c 'p=$(mktemp) || exit 0; cat >"$p"; setsid sh -c "{} <\"\$0\"; rm -f \"\$0\"" "$p" >/dev/null 2>&1 </dev/null & exit 0'"#,
                env.nostr_summary_hook
            ),
            "timeout": 10,
        }] }));
    }
    if gates.ontology_monitor {
        session_end.push(serde_json::json!({ "hooks": [{
            "type": "command",
            // The hook detaches its 180 s review and returns at once, so a
            // SessionEnd (exit, /clear) never waits on the GLM call.
            "command": format!("node {} || true", env.ontology_monitor_hook),
            "timeout": 10,
        }] }));
    }

    serde_json::json!({
        "PreToolUse": [
            {"matcher": "Bash", "hooks": [cmd("pre-command", 5)]},
            {"matcher": "Write|Edit|MultiEdit", "hooks": [cmd("pre-edit", 5)]},
        ],
        "PostToolUse": [
            {"matcher": "Write|Edit|MultiEdit", "hooks": [cmd("post-edit", 10)]},
            {"matcher": "Bash", "hooks": [cmd("post-command", 5)]},
        ],
        "SessionStart": [{"hooks": [cmd("session-restore", 15)]}],
        "SessionEnd": session_end,
    })
}

/// POSIX single-quote a value for a hook command line.
fn sh_quote(v: &str) -> String {
    format!("'{}'", v.replace('\'', r"'\''"))
}

/// ADR-2146: register `activity-sink.cjs` on the selected events of one profile.
///
/// The profile's `settings.json` is rewritten whole every boot, so the entry is
/// self-healing by construction and absent whenever the gate is off. The url,
/// the token's FILE path / ENV NAME and the event list are inlined into the
/// command (hook env is the command's); the token value never is. The profile
/// name becomes the actor label. `post_tool_use` carries a file-tool matcher so
/// node never starts for a Bash call.
fn add_activity_sink_hooks(hooks: &mut Value, env: &Env, sink: &ActivitySink, profile: &str) {
    let Some(map) = hooks.as_object_mut() else {
        return;
    };
    let mut pfx = format!(
        "ACTIVITY_SINK_URL={} ACTIVITY_SINK_EVENTS={} ACTIVITY_SINK_ACTOR={}",
        sh_quote(&sink.url),
        sink.events.join(","),
        sh_quote(profile)
    );
    if !sink.token_file.is_empty() {
        pfx.push_str(&format!(
            " ACTIVITY_SINK_TOKEN_FILE={}",
            sh_quote(&sink.token_file)
        ));
    }
    if !sink.token_env.is_empty() {
        pfx.push_str(&format!(" ACTIVITY_SINK_TOKEN_ENV={}", sink.token_env));
    }
    for ev in &sink.events {
        let (event, matcher) = match ev.as_str() {
            "post_tool_use" => (
                "PostToolUse",
                Some("Read|Edit|Write|MultiEdit|NotebookEdit|Grep|Glob"),
            ),
            "user_prompt" => ("UserPromptSubmit", None),
            "stop" => ("Stop", None),
            _ => continue,
        };
        let mut group = Map::new();
        if let Some(m) = matcher {
            group.insert("matcher".into(), Value::String(m.into()));
        }
        group.insert(
            "hooks".into(),
            serde_json::json!([{
                "type": "command",
                "command": format!("{pfx} node {} {event} || true", env.activity_sink_hook),
                "timeout": 3,
            }]),
        );
        let slot = map
            .entry(event.to_string())
            .or_insert_with(|| Value::Array(Vec::new()));
        if let Some(arr) = slot.as_array_mut() {
            arr.push(Value::Object(group));
        }
    }
}

fn write_text(path: &Path, content: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(path, content).map_err(|e| format!("{}: {e}", path.display()))
}

/// Replace `target` with a symlink to `source`, clearing whatever is there.
///
/// A broken symlink reports `exists() == False` in Python but is caught by the
/// `or target.is_symlink()` arm; `symlink_metadata` is the Rust equivalent that
/// does not follow the link.
fn symlink_replace(target: &Path, source: &Path) -> Result<(), String> {
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    if let Ok(md) = std::fs::symlink_metadata(target) {
        let removed = if md.file_type().is_symlink() || md.is_file() {
            std::fs::remove_file(target)
        } else {
            std::fs::remove_dir_all(target)
        };
        removed.map_err(|e| format!("{}: {e}", target.display()))?;
    }
    std::os::unix::fs::symlink(source, target).map_err(|e| format!("{}: {e}", target.display()))
}

fn str_list(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().map(|x| as_string(Some(x))).collect())
        .unwrap_or_default()
}

/// Events voicelink's recorder is registered on (ADR-2151).
const VOICELINK_EVENTS: [&str; 2] = ["Stop", "Notification"];
/// Canonical recorder command; mirrors the root-session block in
/// config/entrypoint-unified.sh. Stable /opt path, never /nix/store.
const VOICELINK_RECORD_COMMAND: &str =
    "/opt/agentbox/bin/voice-paned record --source claude || true";
/// Hook timeout in SECONDS.
const VOICELINK_HOOK_TIMEOUT_S: u64 = 5;

fn build_profile(name: &str, config: &Value, env: &Env, gates: &Gates) -> Result<(), String> {
    let root = env.workspace.join("profiles").join(name);
    let claude_dir = root.join(".claude");

    let mut env_lines = vec![
        "# Generated by Agentbox".to_string(),
        format!("AGENT_STACK={name}"),
    ];
    for key in str_list(&config["env"]) {
        env_lines.push(format!("{key}={}", std::env::var(&key).unwrap_or_default()));
    }

    symlink_replace(&root.join("projects"), &env.shared_projects_root)?;
    symlink_replace(&root.join("workspace"), &env.workspace)?;
    write_text(&root.join(".env"), &(env_lines.join("\n") + "\n"))?;

    for extra in config.get("extra_dirs").map(str_list).unwrap_or_default() {
        let d = root.join(extra);
        std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    }

    let skills = str_list(&config["skills"]);
    let tools = str_list(&config["tools"]);
    let layout = env
        .workspace
        .join(".config/zellij/layouts")
        .join(format!("{name}.kdl"));
    let skill_index = env.skills_tree.join("SKILL-DIRECTORY.md");

    let mut readme = vec![
        format!("# {name}"),
        String::new(),
        "Provisioned stack profile for Agentbox.".into(),
        String::new(),
        format!(
            "Shared external projects mount: {}",
            env.shared_projects_root.display()
        ),
        format!("Shared workspace mount: {}", env.workspace.display()),
        format!("Shared skills tree: {}", env.skills_tree.display()),
        format!("Zellij layout: {}", layout.display()),
        format!("Agent URN: urn:agentbox:agent:{name}"),
        String::new(),
        "Tools:".into(),
    ];
    readme.extend(tools.iter().map(|t| format!("- {t}")));
    readme.push(String::new());
    readme.push("Recommended skills:".into());
    readme.extend(skills.iter().map(|s| format!("- {s}")));
    readme.push(String::new());
    readme.push(format!(
        "Progressive disclosure index: {}",
        skill_index.display()
    ));
    readme.push(String::new());
    write_text(&root.join("README.md"), &readme.join("\n"))?;

    // Profiles hosting a non-Claude agent manage their own config format.
    if config
        .get("no_claude_settings")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Ok(());
    }

    let mut settings_env = Map::new();
    settings_env.insert(
        "CLAUDE_FLOW_HOOKS_ENABLED".into(),
        Value::String("true".into()),
    );
    settings_env.insert(
        "CLAUDE_FLOW_V3_ENABLED".into(),
        Value::String("true".into()),
    );
    settings_env.insert(
        "TRANSFORMERS_CACHE".into(),
        Value::String(env.hf_cache.clone()),
    );
    settings_env.insert("HF_HOME".into(), Value::String(env.hf_cache.clone()));
    if gates.mobile_bridge && !gates.summary_model.is_empty() {
        settings_env.insert(
            "AGENTBOX_ZAI_MODEL".into(),
            Value::String(gates.summary_model.clone()),
        );
    }
    if gates.ontology_monitor {
        settings_env.insert(
            "AGENTBOX_ONTOLOGY_MONITOR".into(),
            Value::String("1".into()),
        );
        settings_env.insert(
            "AGENTBOX_ONTOLOGY_MONITOR_MODE".into(),
            Value::String(gates.ontology_monitor_mode.clone()),
        );
    }
    if !gates.zai_reasoning_effort.is_empty() {
        settings_env.insert(
            "AGENTBOX_ZAI_REASONING_EFFORT".into(),
            Value::String(gates.zai_reasoning_effort.clone()),
        );
    }

    let mut hooks = learning_hooks(env, gates);
    // Isolated profiles replace CLAUDE_CONFIG_DIR, so root settings are not
    // inherited. Keep the managed floor's recording promise in every profile.
    if gates.floor {
        for event in ["Stop", "SubagentStop", "UserPromptSubmit"] {
            hooks.as_object_mut().unwrap()
                .entry(event.to_string())
                .or_insert_with(|| Value::Array(Vec::new()))
                .as_array_mut().unwrap()
                .push(serde_json::json!({"hooks": [{
                    "type": "command",
                    "command": format!(
                        "WORKSPACE={} node /opt/agentbox/config/hooks/decline-recorder.cjs {event} || true",
                        sh_quote(&env.workspace.to_string_lossy())
                    ),
                    "timeout": 10
                }]}));
        }
    }
    // ADR-2151: voicelink's event spool. The profile settings file is rewritten
    // whole on every projection, so a stale command self-heals by construction.
    if gates.voicelink_record {
        for event in VOICELINK_EVENTS {
            hooks
                .as_object_mut()
                .unwrap()
                .entry(event.to_string())
                .or_insert_with(|| Value::Array(Vec::new()))
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!({"hooks": [{
                    "type": "command",
                    "command": VOICELINK_RECORD_COMMAND,
                    "timeout": VOICELINK_HOOK_TIMEOUT_S
                }]}));
        }
    }
    if gates.session_plane {
        for event in ["UserPromptSubmit", "Stop", "Notification"] {
            hooks.as_object_mut().unwrap().entry(event.to_string())
                .or_insert_with(|| Value::Array(Vec::new())).as_array_mut().unwrap()
                .push(serde_json::json!({"hooks": [{
                    "type": "command",
                    "command": format!("node /opt/agentbox/config/hooks/session-state.cjs {event} || true"),
                    "timeout": 3
                }]}));
        }
    }
    if let Some(sink) = &gates.activity_sink {
        add_activity_sink_hooks(&mut hooks, env, sink, name);
    }
    // ADR-2226: a function-hook compaction leaves tool_result rows pointing before
    // compact_boundary, so resume drops the history. Isolated profiles do not inherit
    // root settings; repair their transcripts too. The hook honours
    // AGENTBOX_TRANSCRIPT_REPAIR=0 and the path comes from the hook input.
    for event in ["PostCompact", "Stop", "SessionEnd"] {
        hooks.as_object_mut().unwrap()
            .entry(event.to_string())
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut().unwrap()
            .push(serde_json::json!({"hooks": [{
                "type": "command",
                "command": format!("node /opt/agentbox/config/hooks/transcript-repair.cjs {event} || true"),
                "timeout": 15
            }]}));
    }

    let settings = serde_json::json!({
        "stack": name,
        "skillsDirectory": env.skills_tree.to_string_lossy(),
        "progressiveDisclosureIndex": skill_index.to_string_lossy(),
        "sharedProjectsRoot": env.shared_projects_root.to_string_lossy(),
        "zellijLayout": layout.to_string_lossy(),
        "recommendedSkills": skills,
        "tooling": tools,
        "agentUrn": format!("urn:agentbox:agent:{name}"),
        "didTemplate": "did:nostr:{AGENTBOX_PUBKEY_HEX}",
        "env": Value::Object(settings_env),
        "hooks": hooks,
    });

    symlink_replace(&claude_dir.join("skills"), &env.skills_tree)?;
    write_text(
        &claude_dir.join("settings.json"),
        &(jsonio::dumps(&settings) + "\n"),
    )
}

pub fn provision() -> Result<(), String> {
    let env = Env::from_process();
    let text = std::fs::read_to_string(&env.agentbox_config)
        .map_err(|e| format!("{}: {e}", env.agentbox_config.display()))?;
    let cfg =
        tomlval::parse(&text).map_err(|e| format!("{}: {e}", env.agentbox_config.display()))?;
    let gates = Gates::from_manifest(&cfg);

    let stacks: Value = serde_json::from_str(STACKS_JSON).expect("baked STACKS is valid JSON");
    let stack_map = stacks.as_object().expect("STACKS is an object");

    for (name, stack) in stack_map {
        build_profile(name, stack, &env, &gates)?;
    }

    let mut manifest = Map::new();
    manifest.insert(
        "generated_from".into(),
        Value::String(env.agentbox_config.to_string_lossy().into_owned()),
    );
    manifest.insert(
        "skills_tree".into(),
        Value::String(env.skills_tree.to_string_lossy().into_owned()),
    );
    manifest.insert(
        "shared_projects_root".into(),
        Value::String(env.shared_projects_root.to_string_lossy().into_owned()),
    );
    manifest.insert("stacks".into(), stacks.clone());
    manifest.insert(
        "toolchains".into(),
        cfg.get("toolchains")
            .cloned()
            .unwrap_or_else(|| Value::Object(Map::new())),
    );

    write_text(
        &env.workspace.join(".agentbox/stack-manifest.json"),
        &(jsonio::dumps(&Value::Object(manifest)) + "\n"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn test_env(root: &Path) -> Env {
        Env {
            workspace: root.join("ws"),
            skills_tree: "/opt/agentbox/skills".into(),
            agentbox_config: root.join("agentbox.toml"),
            shared_projects_root: "/projects".into(),
            hook_adapter: "/opt/agentbox/config/hooks/claude-flow-hook-adapter.cjs".into(),
            nostr_summary_hook: "nostr-pod-bridge session-summary".into(),
            ontology_monitor_hook: "/opt/agentbox/config/hooks/ontology-monitor.cjs".into(),
            activity_sink_hook: "/opt/agentbox/config/hooks/activity-sink.cjs".into(),
            hf_cache: "/home/devuser/.cache/huggingface".into(),
        }
    }

    fn no_gates() -> Gates {
        Gates {
            floor: false,
            voicelink_record: false,
            session_plane: false,
            mobile_bridge: false,
            summary_model: String::new(),
            zai_reasoning_effort: String::new(),
            ontology_monitor: false,
            ontology_monitor_mode: "dryrun".into(),
            activity_sink: None,
        }
    }

    #[test]
    fn baked_stacks_parse_and_carry_every_profile() {
        let stacks: Value = serde_json::from_str(STACKS_JSON).unwrap();
        let names: Vec<&String> = stacks.as_object().unwrap().keys().collect();
        assert_eq!(
            names,
            vec![
                "claude-core",
                "ruflo-orchestrator",
                "qe-fleet",
                "nagual-qe",
                "rust-builder",
                "docs-latex",
                "zai",
                "openrouter",
                "antigravity",
                "deepseek",
                "perplexity",
                "gemma",
                "codex",
            ]
        );
    }

    #[test]
    fn base_hooks_have_no_session_end_extras() {
        let tmp = std::env::temp_dir();
        let h = learning_hooks(&test_env(&tmp), &no_gates());
        assert_eq!(h["SessionEnd"].as_array().unwrap().len(), 1);
        assert!(h["PreToolUse"][0]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .ends_with("pre-command || true"));
    }

    #[test]
    fn mobile_bridge_and_monitor_append_session_end_hooks_in_order() {
        let tmp = std::env::temp_dir();
        let gates = Gates {
            floor: false,
            voicelink_record: false,
            session_plane: false,
            mobile_bridge: true,
            summary_model: "glm-5.3".into(),
            zai_reasoning_effort: String::new(),
            ontology_monitor: true,
            ontology_monitor_mode: "dryrun".into(),
            activity_sink: None,
        };
        let h = learning_hooks(&test_env(&tmp), &gates);
        let se = h["SessionEnd"].as_array().unwrap();
        assert_eq!(se.len(), 3);
        assert!(se[1]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .contains("nostr-pod-bridge session-summary"));
        // Detached so exit and /clear never wait on the digest.
        assert!(se[1]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .contains("setsid"));
        assert_eq!(se[1]["hooks"][0]["timeout"], 10);
        assert!(se[2]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .contains("ontology-monitor.cjs"));
    }

    #[test]
    fn every_profile_hook_timeout_is_seconds_and_route_is_gone() {
        let tmp = std::env::temp_dir();
        let gates = Gates {
            floor: false,
            voicelink_record: false,
            session_plane: false,
            mobile_bridge: true,
            summary_model: "glm-5.3".into(),
            zai_reasoning_effort: String::new(),
            ontology_monitor: true,
            ontology_monitor_mode: "dryrun".into(),
            activity_sink: None,
        };
        let h = learning_hooks(&test_env(&tmp), &gates);
        let all = crate::hooks::all_timeouts(&h);
        assert!(all.len() >= 8);
        for (event, cmd, t) in all {
            assert!(
                t >= 1.0 && t <= crate::hooks::MAX_TIMEOUT_S as f64,
                "{event} `{cmd}` timeout {t} is not seconds"
            );
        }
        assert!(
            h.get("UserPromptSubmit").is_none(),
            "per-turn route hook is retired"
        );
        // The ontology review detaches, so its registration must not budget 180 s.
        assert_eq!(h["SessionEnd"][2]["hooks"][0]["timeout"], 10);
    }

    #[test]
    fn gates_default_to_off_with_dryrun_mode() {
        let cfg = tomlval::parse("[core]\nx = 1\n").unwrap();
        let g = Gates::from_manifest(&cfg);
        assert!(!g.mobile_bridge && !g.ontology_monitor);
        assert_eq!(g.ontology_monitor_mode, "dryrun");
        assert!(g.summary_model.is_empty());
    }

    #[test]
    fn summary_model_is_suppressed_when_the_bridge_is_off() {
        let cfg = tomlval::parse(
            "[sovereign_mesh.mobile_bridge]\nenabled = false\nsummary_model = \"glm-5.3\"\n",
        )
        .unwrap();
        assert!(Gates::from_manifest(&cfg).summary_model.is_empty());
    }

    #[test]
    fn no_claude_settings_profiles_skip_the_settings_file() {
        let tmp = tempdir();
        let env = test_env(&tmp);
        let stacks: Value = serde_json::from_str(STACKS_JSON).unwrap();
        build_profile("perplexity", &stacks["perplexity"], &env, &no_gates()).unwrap();
        assert!(env.workspace.join("profiles/perplexity/README.md").exists());
        assert!(!env
            .workspace
            .join("profiles/perplexity/.claude/settings.json")
            .exists());
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn claude_profiles_write_settings_with_a_trailing_newline() {
        let tmp = tempdir();
        let env = test_env(&tmp);
        let stacks: Value = serde_json::from_str(STACKS_JSON).unwrap();
        build_profile("claude-core", &stacks["claude-core"], &env, &no_gates()).unwrap();
        let p = env
            .workspace
            .join("profiles/claude-core/.claude/settings.json");
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.ends_with("}\n"));
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["stack"], "claude-core");
        assert_eq!(v["agentUrn"], "urn:agentbox:agent:claude-core");
        let keys: Vec<&String> = v.as_object().unwrap().keys().collect();
        assert_eq!(keys[0], "stack");
        assert_eq!(keys[keys.len() - 1], "hooks");
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn activity_sink_gate_is_off_unless_enabled_with_a_usable_url() {
        let off = |toml: &str| ActivitySink::from_manifest(&tomlval::parse(toml).unwrap());
        assert!(off("[core]\nx = 1\n").is_none());
        assert!(
            off("[integrations.activity_sink]\nenabled = false\nurl = \"http://s:1/a\"\n")
                .is_none()
        );
        assert!(off("[integrations.activity_sink]\nenabled = true\nurl = \"\"\n").is_none());
        assert!(
            off("[integrations.activity_sink]\nenabled = true\nurl = \"ftp://s/a\"\n").is_none()
        );
        assert!(
            off("[integrations.activity_sink]\nenabled = true\nurl = \"http://s/a b\"\n").is_none()
        );
        assert!(off(
            "[integrations.activity_sink]\nenabled = true\nurl = \"http://s/a\"\nevents = []\n"
        )
        .is_none());
        assert!(off("[integrations.activity_sink]\nenabled = true\nurl = \"http://s/a\"\ntoken_env = \"X;rm\"\n").is_none());
        let on = off(
            "[integrations.activity_sink]\nenabled = true\nurl = \"http://s:4101/ingest/v1/activity\"\n\
             token_file = \"/run/tok\"\nevents = [\"stop\", \"bogus\", \"post_tool_use\"]\n",
        )
        .unwrap();
        // Canonical order, unknown names dropped.
        assert_eq!(on.events, vec!["post_tool_use", "stop"]);
        assert_eq!(on.token_file, "/run/tok");
        let all =
            off("[integrations.activity_sink]\nenabled = true\nurl = \"https://s/a\"\n").unwrap();
        assert_eq!(all.events, vec!["post_tool_use", "user_prompt", "stop"]);
    }

    #[test]
    fn floor_recording_follows_the_gate_in_isolated_profiles() {
        let tmp = tempdir();
        let env = test_env(&tmp);
        let stacks: Value = serde_json::from_str(STACKS_JSON).unwrap();
        let settings = env
            .workspace
            .join("profiles/openrouter/.claude/settings.json");
        for (manifest, enabled) in [
            ("", true),
            ("[claude_code]\nfloor = false\n", false),
            ("[claude_code]\nfloor = true\n", true),
        ] {
            let gates = Gates::from_manifest(&tomlval::parse(manifest).unwrap());
            build_profile("openrouter", &stacks["openrouter"], &env, &gates).unwrap();
            let data: Value =
                serde_json::from_str(&std::fs::read_to_string(&settings).unwrap()).unwrap();
            for event in ["Stop", "SubagentStop", "UserPromptSubmit"] {
                let matches: Vec<_> = crate::hooks::all_timeouts(&data["hooks"])
                    .into_iter()
                    .filter(|(e, cmd, _)| e == event && cmd.contains("decline-recorder.cjs"))
                    .collect();
                assert_eq!(matches.len(), usize::from(enabled), "{event}: {manifest}");
                if enabled {
                    assert!(matches[0].1.contains(&format!(
                        "WORKSPACE={}",
                        sh_quote(&env.workspace.to_string_lossy())
                    )));
                    assert!(matches[0].1.ends_with(&format!("{event} || true")));
                    assert_eq!(matches[0].2, 10.0);
                }
            }
        }
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn voicelink_recorder_follows_both_gates_in_every_profile() {
        let stacks: Value = serde_json::from_str(STACKS_JSON).unwrap();
        for (manifest, enabled) in [
            ("", false),
            ("[voicelink]\nenabled = true\n", true),
            ("[voicelink]\nenabled = true\nrecord_events = true\n", true),
            (
                "[voicelink]\nenabled = true\nrecord_events = false\n",
                false,
            ),
            (
                "[voicelink]\nenabled = false\nrecord_events = true\n",
                false,
            ),
        ] {
            let tmp = tempdir();
            let env = test_env(&tmp);
            let gates = Gates::from_manifest(&tomlval::parse(manifest).unwrap());
            build_profile("openrouter", &stacks["openrouter"], &env, &gates).unwrap();
            let settings = env
                .workspace
                .join("profiles/openrouter/.claude/settings.json");
            let text = std::fs::read_to_string(&settings).unwrap();
            let data: Value = serde_json::from_str(&text).unwrap();
            assert!(!text.contains("/nix/store"), "{manifest}");
            for event in ["Stop", "Notification"] {
                let found: Vec<_> = crate::hooks::all_timeouts(&data["hooks"])
                    .into_iter()
                    .filter(|(e, cmd, _)| e == event && cmd.contains("voice-paned"))
                    .collect();
                assert_eq!(found.len(), usize::from(enabled), "{event}: {manifest}");
                if enabled {
                    assert_eq!(
                        found[0].1,
                        "/opt/agentbox/bin/voice-paned record --source claude || true"
                    );
                    assert_eq!(found[0].2, 5.0);
                }
            }
            std::fs::remove_dir_all(&tmp).ok();
        }
    }

    #[test]
    fn voicelink_recorder_hooks_are_governed_by_the_shipped_registry() {
        let rules =
            crate::hooks::parse_registry(include_str!("../../../config/registered-hooks.txt"))
                .unwrap();
        assert!(rules.iter().any(|r| matches!(
            r,
            crate::hooks::Rule::Own { marker, events, timeout: Some(5) }
                if marker == "voice-paned"
                    && events.iter().any(|e| e == "Stop")
                    && events.iter().any(|e| e == "Notification")
        )));
    }

    #[test]
    fn activity_sink_registers_per_profile_without_the_token_value() {
        let tmp = tempdir();
        let env = test_env(&tmp);
        let mut gates = no_gates();
        gates.activity_sink = Some(ActivitySink {
            url: "http://sink:4101/ingest/v1/activity".into(),
            token_file: "/run/secrets/it's/token".into(),
            token_env: "SINK_TOKEN".into(),
            events: vec!["post_tool_use".into(), "user_prompt".into(), "stop".into()],
        });
        let stacks: Value = serde_json::from_str(STACKS_JSON).unwrap();
        build_profile("claude-core", &stacks["claude-core"], &env, &gates).unwrap();
        let text = std::fs::read_to_string(
            env.workspace
                .join("profiles/claude-core/.claude/settings.json"),
        )
        .unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        let h = &v["hooks"];
        // The learning hook on PostToolUse stays; the sink is appended with its matcher.
        let post = h["PostToolUse"].as_array().unwrap();
        let sink = post.last().unwrap();
        assert_eq!(
            sink["matcher"],
            "Read|Edit|Write|MultiEdit|NotebookEdit|Grep|Glob"
        );
        let cmd = sink["hooks"][0]["command"].as_str().unwrap();
        assert!(cmd.starts_with("ACTIVITY_SINK_URL='http://sink:4101/ingest/v1/activity' "));
        assert!(cmd.contains("ACTIVITY_SINK_ACTOR='claude-core'"));
        assert!(cmd.contains(r"ACTIVITY_SINK_TOKEN_FILE='/run/secrets/it'\''s/token'"));
        assert!(cmd.contains("ACTIVITY_SINK_TOKEN_ENV=SINK_TOKEN"));
        assert!(cmd.ends_with("activity-sink.cjs PostToolUse || true"));
        assert_eq!(sink["hooks"][0]["timeout"], 3);
        for evt in ["UserPromptSubmit", "Stop"] {
            let c = h[evt][0]["hooks"][0]["command"].as_str().unwrap();
            assert!(
                c.ends_with(&format!("activity-sink.cjs {evt} || true")),
                "{c}"
            );
        }
        for (event, cmd, t) in crate::hooks::all_timeouts(h) {
            assert!(
                t >= 1.0 && t <= crate::hooks::MAX_TIMEOUT_S as f64,
                "{event} `{cmd}` {t}"
            );
        }
        std::fs::remove_dir_all(&tmp).ok();

        // Off: no trace in the profile.
        let tmp = tempdir();
        let env = test_env(&tmp);
        build_profile("claude-core", &stacks["claude-core"], &env, &no_gates()).unwrap();
        let text = std::fs::read_to_string(
            env.workspace
                .join("profiles/claude-core/.claude/settings.json"),
        )
        .unwrap();
        assert!(!text.contains("activity-sink"));
        std::fs::remove_dir_all(&tmp).ok();
    }

    fn tempdir() -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "abm-stacks-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }
}
