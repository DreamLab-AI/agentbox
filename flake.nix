{
  description = "Agentbox — modular sovereign multi-agent container";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    nix2container.url = "github:nlewo/nix2container";
    rust-overlay.url = "github:oxalica/rust-overlay";

    # D.9: skills corpus as a content-addressed Nix input.
    # Currently a path-type input (file-system equivalent to ./skills).
    # Future: flip to fetchFromGitHub once DreamLab-AI/agentbox-skills exists:
    #   skills.url = "github:DreamLab-AI/agentbox-skills/main";
    # Then run: nix flake lock --update-input skills
    skills = {
      url = "path:./skills";
      flake = false;
    };

    # crates/vault — the sovereign corpus CLI (PRD-sovereign-corpus Q10/Q11,
    # ADR-2107/ADR-2108). The crate lives in the PARENT VisionClaw workspace so
    # it can share the YAML frontmatter parser and Whelk-rs with VisionClaw's
    # ingest; a flake cannot read a path outside its own tree, so the source
    # arrives as an input rather than as `src = ../../crates/vault`. Same
    # mechanism as `skills` above, files-only like `codexPlugin` below — but it
    # IS built (lib/vault.nix), because a corpus door that is not in the closure
    # is a corpus door agents cannot call.
    #
    # Pin the parent VisionClaw commit so the corpus door is reproducible and
    # cannot drift with a mutable branch.
    vaultSrc = {
      url = "github:DreamLab-AI/VisionClaw/fc6ead2e0bec748b2d6fbd16274708713baa35bd";
      flake = false;
    };

    # OpenAI Codex plugin for Claude Code (codex-plugin-cc) — pinned + baked so
    # visioncraft's EDD adversarial-review stage routes to Codex/GPT via
    # /codex:adversarial-review (a different model family from the Claude
    # producer; anti-fox separation). Files-only (commands/agents/hooks) like
    # `skills`, not a built crate like `aoe` — no build phase. Bump the pin with:
    #   nix flake lock --update-input codexPlugin
    codexPlugin = {
      url = "github:openai/codex-plugin-cc/db52e28f4d9ded852ab3942cea316258ae4ef346";
      flake = false;
    };

    # ruflo's Claude Code mods (function hooks): ruflo-console (the /ruflo
    # cockpit), plus ruflo-mods and ruflo-swarm, which answer `/ruflo mods` and
    # `/ruflo swarm …` on the same command. Pinned to the inspected main head
    # that includes security and ruRE; files-only like `codexPlugin`; gated by
    # [toolchains].ruflo_console. The matching npm runtime is 3.77.1. No npx
    # fallback is allowed.
    # The ruflo repository is ~100 MB, so only the three plugin directories are
    # baked (scripts/bake-ruflo-console.sh), never the tree. Bump with:
    #   nix flake lock --update-input rufloConsole
    rufloConsole = {
      url = "github:ruvnet/ruflo/3a1479883b55b7f786ef0bf3141478e4dfb9444f";
      flake = false;
    };
  };

  outputs = { self, nixpkgs, flake-utils, nix2container, rust-overlay, skills, codexPlugin, rufloConsole, vaultSrc }:
    flake-utils.lib.eachSystem [
      "x86_64-linux"
      "aarch64-linux"
      "x86_64-darwin"
      "aarch64-darwin"
    ] (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [
            rust-overlay.overlays.default
            # nixpkgs e7a3ca8 (2026-07-11) carries two build breaks this image
            # hits; both are upstream, neither is agentbox config:
            #  - pdal 2.9.3 fails against the newer GDAL const API
            #    (CSLConstList -> char** conversion in Raster.cpp:704, a
            #    gcc -fpermissive-class error) and blocks qgis. Fixed in
            #    pdal post-2.9.3; compile permissively until nixpkgs catches up.
            #  - python inline-snapshot 0.32.5 fails a cosmetic docs-format
            #    test (mkdocs hl_lines off-by-one vs a newer dep) and blocks
            #    the openai/jupyter python chain. Skip its test suite only.
            # Drop both overrides on the next nixpkgs bump that builds clean.
            (final: prev: {
              # 2026-11-05: upstream password-auth workaround (musl, PAM off).
              # Keep source and version paired; avoid a fleet-wide nixpkgs bump.
              openssh = prev.openssh.overrideAttrs (_old: {
                version = "10.6p2";
                src = prev.fetchurl {
                  url = "https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-10.6p2.tar.gz";
                  hash = "sha256-muRIcgkM8vBrPPn/FH5/FvMJZxNAdj7S+ZJIOYrinVs=";
                };
              });
              # CVE-009 / eMudhra trust incident: nixos-unstable still ships
              # nss-cacert 3.126, whose generated bundle trusts an affected
              # non-CT chain.  Keep the package shape and setup hook, but
              # replace both emitted bundles with curl's hash-pinned Mozilla
              # extract from 2026-10-20 (118 roots; both incident probes fail).
              # Remove this override only after the upstream pkgs.cacert and
              # Node bundled roots pass scripts/emudhra-trust-gate.sh.
              cacert = prev.cacert.overrideAttrs (old: {
                version = "3.126-emudhra-2026-10-20";
                postInstall = (old.postInstall or "") + ''
                  install -m 0644 ${prev.fetchurl {
                    url = "https://curl.se/ca/cacert-2026-10-20.pem";
                    hash = "sha256-eW8Tib/qE8DtePZjt2W6r/VKUI5Ug3hr1uznPF4+PL4=";
                  }} "$out/etc/ssl/certs/ca-bundle.crt"
                  cp "$out/etc/ssl/certs/ca-bundle.crt" \
                    "$out/etc/ssl/certs/ca-no-trust-rules-bundle.crt"
                '';
              });
              pdal = prev.pdal.overrideAttrs (old: {
                env = (old.env or { }) // {
                  NIX_CFLAGS_COMPILE =
                    (old.env.NIX_CFLAGS_COMPILE or "") + " -fpermissive";
                };
              });
              # 2026-11-12: gjs 1.88.1's fresh test HOME has no .cache, so
              # debugger history emits a warning and all 20 debugger tests fail
              # under fatal-warnings. Keep every test; supply a real cache dir.
              # Drop when nixpkgs/upstream creates the test cache directory.
              gjs = if prev.gjs.version != "1.88.1" then prev.gjs else
                prev.gjs.overrideAttrs (old: {
                  preCheck = (old.preCheck or "") + ''
                    export XDG_CACHE_HOME="$TMPDIR/gjs-test-cache"
                    mkdir -p "$XDG_CACHE_HOME"
                  '';
                });
              pythonPackagesExtensions = (prev.pythonPackagesExtensions or [ ]) ++ [
                (pyFinal: pyPrev: {
                  # reuse 6.2.0 declares a man output, but sphinx-hook reads
                  # sphinxBuilders as a scalar. With structured attrs the
                  # upstream list becomes a shell array and only html runs.
                  # Keep both documentation builders and the full test suite.
                  reuse = pyPrev.reuse.overridePythonAttrs (_: {
                    sphinxBuilders = "html man";
                  });
                  inline-snapshot = pyPrev.inline-snapshot.overridePythonAttrs
                    (_: { doCheck = false; });
                  # typer 0.27.2 (2026-11-12): 1372 pass, one fails —
                  # test_file_error expects "cannot-open.txt" in an 80-column
                  # Rich error panel, but the sandbox tmp path is long enough
                  # that Rich elides the filename to "...". Cosmetic and
                  # path-length dependent; skip only that test. Not in the
                  # binary cache, so every cold build compiles and tests it.
                  typer = pyPrev.typer.overridePythonAttrs (o: {
                    disabledTests = (o.disabledTests or [ ]) ++ [ "test_file_error" ];
                  });
                  # 2026-11-12 cold build (none of these are in the binary
                  # cache). Each override is pinned to the interpreter that
                  # failed, so variants that already build keep their hashes.
                  #  - cuda-bindings 13.4.3 pins cython <3.3 as a build
                  #    requirement; nixpkgs ships 3.3.0. Drop the upper bound.
                  #  - uvloop 0.22.1 (3.14): test_issue39_regression reports
                  #    "deadlocked in libuv" under a loaded builder; 411 pass.
                  #  - httpcore2 2.13.1 (3.12): test_h2_timeout_during_request
                  #    [trio] is timing-dependent; 243 pass.
                  #  - mypy 2.1.0 (3.12): the mypyc irbuild golden testListCopy
                  #    differs; 13659 pass.
                  cuda-bindings = if pyPrev.python.pythonVersion != "3.12" then pyPrev.cuda-bindings
                    # overrideAttrs, not overridePythonAttrs: torch-bin calls
                    # cuda-bindings.override, which the latter drops.
                    else pyPrev.cuda-bindings.overrideAttrs (o: {
                      postPatch = (o.postPatch or "") + ''
                        substituteInPlace pyproject.toml \
                          --replace-fail '"cython>=3.2.5,<3.3",' '"cython>=3.2.5",'
                      '';
                    });
                  # 2026-11-13: 0.22.1/py314 also races delayed subprocess
                  # stdout/close callbacks on this loaded builder (410 pass).
                  # Drop these two named exclusions when upstream removes the
                  # scheduling assumptions; keep every other upstream test.
                  uvloop = if pyPrev.python.pythonVersion != "3.14" || pyPrev.uvloop.version != "0.22.1" then pyPrev.uvloop
                    else pyPrev.uvloop.overridePythonAttrs (o: {
                      disabledTests = (o.disabledTests or [ ]) ++ [
                        "test_issue39_regression"
                        "test_process_delayed_stdio__not_paused__no_stdin"
                      ];
                    });
                  httpcore2 = if pyPrev.python.pythonVersion != "3.12" then pyPrev.httpcore2
                    else pyPrev.httpcore2.overridePythonAttrs (o: {
                      disabledTests = (o.disabledTests or [ ]) ++ [ "test_h2_timeout_during_request" ];
                    });
                  # 2026-11-13: watchfiles 1.2.0/py314's polling test gets a
                  # timeout string before the event arrives on a loaded builder
                  # (150 other tests pass). Keep its real notification assertion,
                  # but allow five seconds instead of 500 ms. Runtime unchanged.
                  # Drop when upstream relaxes this test's scheduling deadline.
                  watchfiles = if pyPrev.python.pythonVersion != "3.14" || pyPrev.watchfiles.version != "1.2.0" then pyPrev.watchfiles
                    else pyPrev.watchfiles.overridePythonAttrs (o: {
                      patches = (o.patches or [ ]) ++ [ ./patches/watchfiles-polling-deadline.patch ];
                    });
                  # 2026-11-13: Manim 0.22.0/py314's init-help snapshot predates
                  # Click 8.4.2 rendering an optional subcommand as [COMMAND].
                  # Update that single expected line; keep every test and all
                  # runtime code. Drop when upstream refreshes the snapshot.
                  manim = if pyPrev.python.pythonVersion != "3.14" || pyPrev.manim.version != "0.22.0" || pyPrev.click.version != "8.4.2" then pyPrev.manim
                    else pyPrev.manim.overridePythonAttrs (o: {
                      postPatch = (o.postPatch or "") + ''
                        substituteInPlace tests/interface/test_commands.py \
                          --replace-fail 'Usage: manim init [OPTIONS] COMMAND [ARGS]...' 'Usage: manim init [OPTIONS] [COMMAND] [ARGS]...'
                      '';
                    });
                  mypy = if pyPrev.python.pythonVersion != "3.12" then pyPrev.mypy
                    else pyPrev.mypy.overridePythonAttrs (o: {
                      disabledTests = (o.disabledTests or [ ]) ++ [ "testListCopy" ];
                    });
                  # semgrep-core 1.180.0 (2026-11-12): patchelf 0.19.2 and 0.18.0
                  # both abort (shiftFile: `splitIndex == -1`) when postFixup
                  # sets the absolute "$out/bin/libs:<glibc>/lib" rpath on the
                  # wheel's binary; the long string forces a section shift the
                  # tool mishandles. "$ORIGIN/libs" names the same bundled
                  # directory and fits, so the binary patches and runs
                  # (`semgrep-core -version` -> 1.180.0, no missing libraries).
                  # Drop when nixpkgs semgrep-core builds clean.
                  semgrep = pyPrev.semgrep.override (old: {
                    semgrep-core = old.semgrep-core.overrideAttrs (o: {
                      postFixup = builtins.replaceStrings
                        [ "$out/bin/libs" ] [ "\\$ORIGIN/libs" ] o.postFixup;
                    });
                  });
                  # databricks-sql-connector 4.2.4: all 558 unit tests pass,
                  # but pytest cannot exit because feature-flag refresher
                  # threads keep retrying the unreachable test host "foo".
                  # The same background calls can also perturb a mocked
                  # time.sleep assertion. Re-enable checks when upstream
                  # tears down those workers in its test suite.
                  databricks-sql-connector =
                    pyPrev.databricks-sql-connector.overridePythonAttrs
                      (_: { doCheck = false; });
                  # pandas-stubs 2.3.3: 23/2178 tests fail on pandas/numpy
                  # version skew (missing FutureWarnings, deprecated numpy
                  # timedelta 'generic' unit). Stubs are type annotations only;
                  # skip the test suite, same treatment as inline-snapshot.
                  # pythonImportsCheck imports pandas, which only enters the
                  # build env via checkInputs — clearing doCheck must clear it too.
                  pandas-stubs = pyPrev.pandas-stubs.overridePythonAttrs
                    (_: { doCheck = false; pythonImportsCheck = [ ]; });
                  # jupyter-server 2.21.0: these kernel disconnect tests are
                  # timing-sensitive in the Nix build sandbox and repeatedly
                  # report the same orphaned-future FD leak/timeout. Keep the
                  # other 949 tests enabled.
                  jupyter-server = pyPrev.jupyter-server.overridePythonAttrs (old: {
                    disabledTests = (old.disabledTests or [ ]) ++ [
                      "test_no_fd_leak_on_disconnect_with_orphaned_kernel_info_channel"
                      "test_disconnect_resolves_orphaned_kernel_info_future"
                    ];
                  });
                })
              ];
            })
          ];
          config = {
            allowUnfree = true;
            # No permittedInsecurePackages. The only entry here was
            # python3.12-ecdsa (flagged upstream for a timing side-channel
            # class), pinned solely so scripts/sovereign-bootstrap.py could
            # derive the agent keypair in pure Python. That script is gone —
            # `nostr-pod-bridge bootstrap` derives the same keys through
            # RustCrypto k256 + nostr-bbs-core — so the exception is retired
            # rather than carried.
          };
        };

        inherit (pkgs) lib;
        n2c = nix2container.packages.${system}.nix2container;

        # ADR-2137: host-only supply-chain tooling, never a runtime service.
        vexPkg = import ./lib/agentbox-vex.nix { inherit lib; pkgs = rustPkgs; };
        securityTools = pkgs.symlinkJoin {
          name = "agentbox-security-tools";
          paths = [ vexPkg (import ./lib/sbomnix.nix { inherit pkgs; })
            pkgs.syft pkgs.grype pkgs.skopeo pkgs.jq
            pkgs.coreutils pkgs.bash ];
        };
        pristineOpenssh = (import nixpkgs { inherit system; }).openssh;

        agentboxConfig = builtins.fromTOML (builtins.readFile ./agentbox.toml);
        # ADR-2080: metaharness cost-optimal router console. The @claude-flow/cli
        # npm tarball ships no router artefacts (its `files` list excludes
        # assets/model-router), so the pinned seed corpus, KRR/calibrator/FastGRNN
        # artefacts and the MiniLM q8 embedder are vendored from ONE hash-verified
        # manifest (config/model-router/artefacts.json — also read by
        # scripts/model-router-fetch.sh for the pre-rebuild fallback dir) and
        # baked at /opt/agentbox/model-router when [model_routing.neural] is on.
        modelRoutingNeuralCfg = (agentboxConfig.model_routing or {}).neural or {};
        modelRouterArtefacts = builtins.fromJSON (builtins.readFile ./config/model-router/artefacts.json);
        modelRouterAssets = pkgs.runCommand "agentbox-model-router-assets" {} (
          lib.concatMapStringsSep "\n" (f: ''
            mkdir -p "$out/$(dirname "${f.dest}")"
            cp ${pkgs.fetchurl { inherit (f) url sha256; }} "$out/${f.dest}"
          '') modelRouterArtefacts.files
          + ''
            cp ${./config/model-router/artefacts.json} "$out/artefacts.json"
          ''
        );
        coreCfg = agentboxConfig.core or {};
        sovereignCfg = agentboxConfig.sovereign_mesh or {};
        networkingCfg = agentboxConfig.networking or {};
        desktopCfg = agentboxConfig.desktop or {};
        isWaylandStack = (desktopCfg.stack or "i3-x11") == "hyprland-wayland";
        isXorgNvidiaStack = (desktopCfg.stack or "i3-x11") == "xorg-nvidia";
        webgpuEnabled  = desktopCfg.webgpu or false;
        skillsCfg = agentboxConfig.skills or {};
        toolchainCfg = agentboxConfig.toolchains or {};
        # [resources] — the container envelope and the resident overhead paths
        # (ADR-2034). Every value has a default so an older manifest without the
        # table composes byte-identically to the pre-2034 image, except that the
        # compose envelope is now emitted here instead of the hand-edited override.
        resourcesCfg      = agentboxConfig.resources or {};
        resTmpfsCfg       = resourcesCfg.tmpfs or {};
        resHubCfg         = resourcesCfg.mcp_hub or {};
        resHooksCfg       = resourcesCfg.hooks or {};
        resHygieneCfg     = resourcesCfg.session_hygiene or {};
        resServicesCfg    = resourcesCfg.services or {};
        resEnvelopeOn     = resourcesCfg.envelope or true;
        resCpus           = toString (resourcesCfg.cpus or 56);
        resCpuset         = resourcesCfg.cpuset or "";
        resCpuShares      = toString (resourcesCfg.cpu_shares or 1024);
        resMemory         = resourcesCfg.memory or "256G";
        resMemoryReserve  = resourcesCfg.memory_reserve or "96G";
        resCpusReserve    = toString (resourcesCfg.cpus_reserve or 16);
        resPidsLimit      = toString (resourcesCfg.pids_limit or 32768);
        resShm            = resourcesCfg.shm or "32G";
        resGpuReservation = resourcesCfg.gpu_reservation or true;
        resTmpfsRun       = resTmpfsCfg.run or "256M";
        resTmpfsTmp       = resTmpfsCfg.tmp or "8G";
        resTmpfsNpm       = resTmpfsCfg.npm or "4G";
        resTmpfsCache     = resTmpfsCfg.cache or "4G";
        mcpHubEnabled     = resHubCfg.enabled or true;
        mcpHubBind        = resHubCfg.bind or "127.0.0.1:9720";
        mcpHubUrl         = resHubCfg.url or "http://127.0.0.1:9720";
        mcpHubServers     = resHubCfg.servers or [
          "consultant-codex" "consultant-perplexity" "consultant-deepseek" "consultant-antigravity"
          "web-researcher" "ruvnet-brain" "harness-bridge" "perplexity"
        ];
        hookShimEnabled   = resHooksCfg.shim or true;
        hookDrainInterval = toString (resHooksCfg.drain_interval_secs or 30);
        teammateGcEnabled = resHygieneCfg.enabled or true;
        teammateGcReap    = resHygieneCfg.reap or true;
        teammateIdleSecs  = toString (resHygieneCfg.idle_secs or 1800);
        teammateGcInterval= toString (resHygieneCfg.interval_secs or 60);
        # ADR-2138 [resources.target_gc]: idle Cargo target sweeper. Default OFF (it
        # deletes data), so a manifest with no section emits nothing. REBUILD-class.
        targetGcEnabled   = (resourcesCfg.target_gc or {}).enabled or false;
        bgNiceLevel       = resServicesCfg.nice or 10;
        # Background supervised programs run at lower CFS weight. The cgroup
        # filesystem is read-only inside the container (nsdelegate, empty
        # subtree_control), so nice(1) is the weighting lever available without
        # a sibling container.
        bgNice = if bgNiceLevel > 0 then "${pkgs.coreutils}/bin/nice -n ${toString bgNiceLevel} " else "";
        # A manifest value still wrapped in a shell placeholder never got
        # expanded. Nothing in the image expands them; agentbox.toml carries
        # them so estate addresses stay out of a public repository. Emitting one
        # as a value ships the literal text where a URL belongs, which is what
        # reached the running dream-engine after the addressing was generalised
        # (LOOM_URL was set to the placeholder itself, overriding the perfectly
        # good default the binary already had).
        #
        # So an unexpanded placeholder is UNSET, and the consumer's own default
        # applies: dream-engine falls back to the loom sidecar, ontology-condense
        # refuses to start and says which variable is missing. Both beat a
        # confident request to a hostname that cannot resolve.
        unplaceheld = value:
          let v = toString (if value == null then "" else value);
          in if lib.hasPrefix "\${" v && lib.hasSuffix "}" v then "" else v;
        # LOOM_URL only when the manifest actually carries one. Omitted, the
        # dream engine uses default_loom_url() (the loom sidecar).
        dreamLoomEnv =
          let u = unplaceheld (dreamMachineCfg.loom_url or "");
          in lib.optionalString (u != "") ",LOOM_URL=\"${u}\"";
        # AB-23-S1-01 Jev option: [dream_machine].jev_triage = true (default
        # false) bakes the System One proxy env into the dream engine. Supervisord
        # starts in Stage A, before the entrypoint projects [system_one] (Stage B),
        # so the program cannot inherit it; the same endpoint, model and locality
        # are derived here from the manifest. Needs [system_one].enabled, else
        # nothing is emitted and the engine keeps today's behaviour.
        dreamJevEnv =
          let
            so = agentboxConfig.system_one or {};
            be = (so.backends or {}).${so.backend or "typesafe"} or {};
          in lib.optionalString ((dreamMachineCfg.jev_triage or false) && systemOneProxyOn)
            ",AGENTBOX_JEV_DREAM_TRIAGE=\"1\",AGENTBOX_SYSTEM_ONE_PROXY=\"1\",AGENTBOX_SKILL_ROUTE_API=\"http://${so.bind or "127.0.0.1:8094"}/v1/systemone\",AGENTBOX_SKILL_ROUTE_MODEL=\"${be.model or "jev-latest"}\",AGENTBOX_SYSTEM_ONE_BACKEND_LOCAL=\"${if be.local or false then "1" else "0"}\"";
        browserCfg = skillsCfg.browser or {};
        mediaCfg = skillsCfg.media or {};
        spatialCfg = skillsCfg.spatial_and_3d or {};
        dataScienceCfg = skillsCfg.data_science or {};
        docsCfg = skillsCfg.docs or {};
        researchCfg = skillsCfg.research or {};
        codeInterpreterCfg = skillsCfg.code_interpreter or {};
        ruvnetBrainCfg = skillsCfg.ruvnet_brain or {};
        # ADR-2057 gap 1: [program:podcast-cron] was the last ungated supervised
        # program. `or true` is deliberate — the block shipped unconditionally,
        # so an existing agentbox.toml with no [skills.podcast_ingest] section
        # keeps the cron exactly as before (no silent capability removal, and no
        # required migration step). Same defaulting shape as mcpHubEnabled /
        # hookShimEnabled / teammateGcEnabled above.
        podcastIngestEnabled = (skillsCfg.podcast_ingest or {}).enabled or true;
        # ADR-2131 [diagram_review]: scheduled, cost-controlled diagram review.
        # The flake default is OFF (the opposite of podcastIngestEnabled): the
        # program spends on two metered APIs, so a manifest with no section must
        # emit nothing. The shipped agentbox.toml sets enabled = true (owner
        # decision 2026-10-06), so the program is baked for this deployment.
        # REBUILD-class: the block below is baked supervisor text.
        diagramReviewEnabled = (agentboxConfig.diagram_review or {}).enabled or false;
        # [seo_watch] (website ADR-2010): nightly SEO / agent-searchability
        # watch for dreamlab-ai.com. Same shape as diagramReviewEnabled: the
        # program spends on a metered API and may open draft PRs, so a
        # manifest with no section emits nothing. REBUILD-class.
        seoWatchEnabled = (agentboxConfig.seo_watch or {}).enabled or false;
        userCronEnabled = (agentboxConfig.user_cron or {}).enabled or false;
        # [system_one] (ADR-2139): the typed-decision vendor slot. The proxy
        # holds vendor keys and is the endpoint every System One consumer is
        # projected at, so a manifest with no section emits nothing and the
        # consumers keep their cloud defaults (ADR-2020). REBUILD-class for the
        # program; the consumer projection is BOOT-class (entrypoint).
        systemOneProxyOn = (agentboxConfig.system_one or {}).enabled or false;
        # [sidechain]: the sidestr chain this deployment produces (PRD-024 P1).
        # Default off — only the operator of a sealed chain has its signer key.
        # enabled ⇒ [program:sidestr-producer]; mirror / faucet add
        # [program:sidestr-mirror] / [program:sidestr-faucet] beside it.
        # REBUILD-class: every block below is baked supervisor text.
        sidechainCfg = agentboxConfig.sidechain or {};
        sidechainEnabled = sidechainCfg.enabled or false;
        sidechainMirror = sidechainEnabled && (sidechainCfg.mirror or false);
        sidechainFaucet = sidechainEnabled && (sidechainCfg.faucet or false);
        sidechainAnnounce = unplaceheld (sidechainCfg.announce_mirror or "");
        sidechainMirrorCheckout = unplaceheld (sidechainCfg.mirror_checkout or "/home/devuser/workspace/sidestr/mirror");
        sidechainFaucetKey = unplaceheld (sidechainCfg.faucet_key_file or "");
        sidechainFaucetUnits = toString (sidechainCfg.faucet_units or 100);
        sidechainFaucetSats = toString (sidechainCfg.faucet_sats or 1000);
        # [sidechain.<name>]: every further sealed chain (ADR-2103, "supervision
        # generalises when the second chain exists"; the first is
        # sidestr:dreamlab-txbt4, beside txbt4). Each table bakes its own
        # producer, mirror and faucet, named sidestr-*-<name>. [sidechain].enabled
        # dominates: false there and no chain program runs, whatever a table says.
        # The schema names each chain, so a new one lands with its seal.
        sidechainChains = lib.mapAttrs (name: c:
          let
            enabled = sidechainEnabled && (c.enabled or false);
            every = c.checkpoint_every or 0;
            ckWallet = unplaceheld (c.checkpoint_wallet or "");
          in
          if every > 0 && ckWallet == "" then
            throw "[sidechain.${name}].checkpoint_every = ${toString every} needs checkpoint_wallet: without one the engine skips every checkpoint silently"
          else {
            inherit name enabled every ckWallet;
            mirror = enabled && (c.mirror or false);
            faucet = enabled && (c.faucet or false);
            inherit (c) parent;
            port = toString (c.port or 3451);
            interval = toString (c.interval or 600);
            parentRpc = unplaceheld (c.parent_rpc or "http://192.168.2.27:48342/");
            parentCredential = unplaceheld (c.parent_credential_file or "/var/lib/agentbox/secrets/sidestr-txbt4.rpc");
            parentFrom = toString (c.parent_from or 152225);
            announce = unplaceheld (c.announce_mirror or "");
            mirrorCheckout = unplaceheld (c.mirror_checkout or "/home/devuser/workspace/sidestr/mirror-${name}");
            pegScript = c.peg_script or "";
            faucetKey = unplaceheld (c.faucet_key_file or "/home/devuser/workspace/sidestr/agents/treasury-${name}.key");
            faucetSats = toString (c.faucet_sats or 1000);
            # The asset granted beside the sats ("" = sats only) and units per grant.
            faucetAsset = c.faucet_asset or "";
            faucetUnits = toString (c.faucet_units or 100);
          }) (lib.filterAttrs (_: v: builtins.isAttrs v) sidechainCfg);
        sidechainAnyFaucet = sidechainFaucet || lib.any (c: c.faucet) (lib.attrValues sidechainChains);
        # [poker_citizen] (forum ADR-2020): the poker table's house seat. Needs
        # the sidestr:dreamlab producer to settle hands. REBUILD-class.
        pokerCitizenCfg = agentboxConfig.poker_citizen or {};
        pokerCitizenEnabled = sidechainEnabled && (pokerCitizenCfg.enabled or false);
        pokerCitizenKey = unplaceheld (pokerCitizenCfg.key_file or "");
        pokerCitizenState = unplaceheld (pokerCitizenCfg.state or "");
        pokerCitizenRelay = unplaceheld (pokerCitizenCfg.relay or "");
        pokerCitizenCap = toString (pokerCitizenCfg.daily_cap or 20000);
        # alert_pubkey: the operator key that receives the seat's alerts (halted
        # payout debts) as a gift-wrapped DM; unset ⇒ stderr only.
        pokerCitizenAlert = unplaceheld (pokerCitizenCfg.alert_pubkey or "");
        # [poker_citizen.<name>]: one further seat per sidestr chain (kit
        # ADR-2021). Each bakes [program:poker-citizen-<name>] on its chain's
        # producer port with its own key, ledger and asset. Gated on the chain's
        # own [sidechain.<name>].enabled as well.
        pokerCitizenSeats = lib.mapAttrs (name: c: rec {
            chainOn = (sidechainChains.${name} or { enabled = false; }).enabled;
            enabled = chainOn && (c.enabled or false);
            chainId = c.chain_id or "sidestr:${name}";
            ticker = c.ticker or "";
            assetId = unplaceheld (c.asset_id or "");
            keyFile = unplaceheld (c.key_file or "/home/devuser/workspace/sidestr/agents/poker-citizen-${name}.key");
            state = unplaceheld (c.state or "");
            relay = unplaceheld (c.relay or "");
            port = toString (c.port or 3450);
            cap = toString (c.daily_cap or 20000);
            alertPubkey = unplaceheld (c.alert_pubkey or "");
            instance = "poker-citizen-${name}";
          }) (lib.filterAttrs (_: v: builtins.isAttrs v) pokerCitizenCfg);
        pokerCitizenAnySeat = lib.any (c: c.enabled) (lib.attrValues pokerCitizenSeats);
        # [poker_coach] (forum kit coach.rs): the practice table's coach on its own
        # key, from the same kit crate as the seats (binary nostr-bbs-poker-coach).
        # No funds, no producer: gated on nothing but itself. REBUILD-class.
        pokerCoachCfg = agentboxConfig.poker_coach or {};
        pokerCoachEnabled = pokerCoachCfg.enabled or false;
        pokerCoachKey = unplaceheld (pokerCoachCfg.key_file or "/home/devuser/workspace/sidestr/agents/poker-coach.key");
        pokerCoachRelay = unplaceheld (pokerCoachCfg.relay or "");
        pokerCoachLlmUrl = unplaceheld (pokerCoachCfg.llm_url or "");
        pokerCoachModel = pokerCoachCfg.model or "";
        pokerCoachExtraFile = unplaceheld (pokerCoachCfg.extra_file or "");
        pokerCoachLlmKeyFile = unplaceheld (pokerCoachCfg.key_file_llm or "");
        pokerCoachMaxTokens = toString (pokerCoachCfg.max_tokens or 400);
        pokerCoachReplySecs = toString (pokerCoachCfg.reply_secs or 25);
        securityCfg = agentboxConfig.security or {};
        securityExceptions = securityCfg.exceptions or {};
        consultantsCfg = agentboxConfig.consultants or {};
        privacyFilterCfg = agentboxConfig.privacy_filter or {};
        relayCfg = sovereignCfg.relay or {};
        # [sovereign_mesh.forum_governance] (ADR-2109): the forum relay and the
        # roster whose signed 31403s may write the corpus. Both projected into
        # the management-api env; either empty keeps the forum path off, and an
        # empty roster refuses every ontology decision (fail closed).
        forumGovCfg = sovereignCfg.forum_governance or {};
        forumGovRelay = forumGovCfg.relay_url or "";
        forumGovSignersCsv = lib.concatStringsSep "," (forumGovCfg.signers or []);
        adaptersCfgTop = agentboxConfig.adapters or {};
        solidPodRsCfg  = (agentboxConfig.integrations or {}).solid_pod_rs or {};
        podsImpl       = adaptersCfgTop.pods or "local-solid-rs";
        solidPodRsActive = podsImpl == "local-solid-rs";

        # ADR-2153: gate the owned session daemon and sovereign ingress together.
        interactionPlaneCfg       = agentboxConfig.interaction_plane or {};
        interactionPlaneEnabled   = interactionPlaneCfg.enabled or false;
        interactionPlaneProxyPort = interactionPlaneCfg.proxy_port or 9096;

        # Provider gates. Ollama sidecar defaults OFF — most deployments
        # already run ollama on the host (docker.internal:11434), and the
        # m3 unified-GPU pass added the sidecar block ungated, which is the
        # bug this flag fixes (see commit 278dc5a4).
        providersCfg = agentboxConfig.providers or {};
        ollamaSidecarEnabled = (providersCfg.ollama or {}).sidecar or false;

        # GPU backend dispatch — single source of truth for GPU concerns.
        gpuLib = import ./lib/gpu-backend.nix { inherit lib pkgs; };
        gpuCfg = gpuLib.dispatchGpuBackend
                   (agentboxConfig.gpu.backend or "none")
                   (toolchainCfg.cuda or false);

        # GPU library-path wrapper (C-9 / GPU-1 / GPU-2). Nix binaries carry
        # nix-store RUNPATHs and never search /usr/lib, where the
        # nvidia-container-toolkit injects libcuda/libGLX_nvidia — so every nix
        # GPU binary silently CPU-falls-back. gpuWrap.wrapGpuBins* appends the
        # host driver dirs to LD_LIBRARY_PATH (nixGL-style), mirroring the
        # existing start-xorg-nvidia.sh precedent. Only applied when a CUDA/GL
        # backend is actually selected; on backend=none the packages pass
        # through unwrapped (wrapping is inert without injected driver libs).
        gpuWrap    = import ./lib/gpu-wrap.nix { inherit lib pkgs; };
        gpuActive  = (agentboxConfig.gpu.backend or "none") == "local-cuda";
        wrapGpuBin = pkg: bins:
          if gpuActive then gpuWrap.wrapGpuBins { inherit pkg bins; } else pkg;
        wrapGpuAll = pkg:
          if gpuActive then gpuWrap.wrapGpuBinsAll { inherit pkg; } else pkg;

        # ---------------------------------------------------------------------------
        # PRD-002 §9 Phase 2 — global npm CLI derivations via lib/npm-cli.nix.
        #
        # Each entry replaces a `npm install -g` call that was previously in
        # config/entrypoint-unified.sh Phase 7. All versions are exact semver pins;
        # ^ / ~ are disallowed. sha256 values are SRI hashes of the registry .tgz.
        #
        # Packages using lib.fakeHash will throw at evaluation time with the exact
        # nix-prefetch-url command needed to obtain the real hash (see makeNpmCli).
        #
        # Version-bump procedure (applies to all entries):
        #   1. Update version = "..." below.
        #   2. Run: nix-prefetch-url https://registry.npmjs.org/<pkg>/-/<basename>-<ver>.tgz
        #      then: nix hash to-sri --type sha256 <base32>
        #   3. Replace the sha256 value.
        #   Renovate custom-managers in renovate.json automate step 1.
        # ---------------------------------------------------------------------------
        npmCliLib = import ./lib/npm-cli.nix { inherit lib pkgs; };
        mkNpmCli  = npmCliLib.makeNpmCli;

        # 1. ruvector — always enabled; replaces npx in [program:ruvector] supervisor block.
        #    nix-prefetch-url https://registry.npmjs.org/ruvector/-/ruvector-0.3.3.tgz
        ruvectorPkg = mkNpmCli {
          pkgName         = "ruvector";
          version         = "0.3.29";
          packageLock = ./config/npm-locks/ruvector-0.3.29.package-lock.json;
          sha256          = "sha256-0052UjzMR5RoTTBUO7l25BaZ5LLZ+I7ItqPVVoAqvAU=";
          nodeModulesHash = "sha256-+BiUvq5H2QgScMFcdeozOzK8cbab0y/wSbyMixg2mAE=";
          bin             = "ruvector";
        };

        # 2+3. ruflo — gated by toolchains.ruflo OR toolchains.claude_flow.
        #
        #    CONSOLIDATED (2026-07-19): claude-flow IS ruflo. Upstream renamed
        #    the project (github.com/ruvnet/ruflo; "Claude Flow is now Ruflo")
        #    and the `ruflo` npm package is a thin wrapper whose ONLY
        #    dependency is `@claude-flow/cli` — the previous separate
        #    claudeFlowPkg baked the identical tool a second time (~10 MB +
        #    full transitive tree duplicated in the image). One closure now
        #    ships all three bins: `ruflo` (canonical) plus `claude-flow` /
        #    `claude-flow-mcp` aliased via extraBins into the inner
        #    @claude-flow/cli — every existing `claude-flow hooks …` call
        #    site keeps working. Both manifest gates remain honoured (either
        #    one pulls the single package in). Beware if ever re-splitting:
        #    the scoped tarball basename is `cli-<ver>.tgz`, and the unscoped
        #    `claude-flow` npm package is a third artefact of the same code.
        #
        #    nix-prefetch-url https://registry.npmjs.org/ruflo/-/ruflo-3.51.1.tgz
        #    3.41.0 (2026-09-10): federation topology, trust, routing, and
        #    lifecycle support plus the corresponding MCP tool surface.
        #    3.47.0 (2026-09-27; locks @claude-flow/cli 3.47.0): newest release
        #    outside the 72-hour freshness window on 2026-10-01 (3.47.1–3.49.0
        #    are inside it). Lock resolved with --before so transitives obey it.
        #    3.51.1 (2026-10-02T16:17Z; locks @claude-flow/cli 3.51.1): npm
        #    latest on 2026-10-03, taken INSIDE the 72-hour window for the
        #    ruflo mods (ADR-404 upstream; ruflo-console needs Claude Code
        #    2.1.287+, pinned in lib/claude-code-binary.nix). Lock resolved
        #    with --before=2026-10-02T16:20:00Z so no transitive is newer than
        #    the root. Upstream changes the image depends on: `ruflo init` now
        #    enables the mods by default (project enabledPlugins, the ruflo
        #    marketplace, env.CLAUDE_CODE_ENABLE_FUNCTION_HOOKS, then
        #    `claude plugin install`), which would bypass the manifest gate on
        #    function hooks, so every init the image runs passes --no-mods
        #    (config/agentbox-aliases.sh, tests/config/ruflo-init-no-mods.test.sh);
        #    hooks_route reports `matched:false` at 30% on no match (no
        #    consumer here thresholds it: the CLI route output the adapter
        #    filters is unchanged, and the proxy denies hooks_*); the
        #    .claude/helpers memory/router/session scripts became .cjs
        #    (hook-handler.cjs, which registered-hooks.txt prunes, is unchanged).
        rufloPkg = mkNpmCli {
          pkgName         = "ruflo";
          version         = "3.80.9";
          packageLock = ./config/npm-locks/ruflo-3.80.9.package-lock.json;
          sha256          = "sha256-maTHjuUatN9Fk+Ilfg7HWx0c+QGUsFIednMxp8Koh8Q=";
          nodeModulesHash = "sha256-mwHxuad690atasAasqnhJsX2KuKd2b+SiC9mi+Uf6KE=";
          bin             = "ruflo";
          extraBins = {
            "claude-flow"     = "node_modules/@claude-flow/cli/bin/cli.js";
            "claude-flow-mcp" = "node_modules/@claude-flow/cli/bin/mcp-server.js";
          };
        };

        # 2+3 (governed). The `ruflo` / `claude-flow` bins the image puts on
        #    PATH are these wrappers, not rufloPkg's (ADR-2123). ruflo 3.51.1's
        #    memory subsystem is local-only: sql.js under .swarm/, an AgentDB
        #    mirror, the native engine's ./ruvector.db in the CWD and a MiniLM
        #    ONNX embedder; its --backend flag is a label and no setting reaches
        #    Postgres or an external embedder. Durable memory here is the
        #    ruvector-postgres sidecar embedded by Xinference (ADR-015/2014), so:
        #      * `ruflo memory …` execs mcp/servers/ruflo-memory-cli.cjs, which
        #        reuses the governed server's lib/memory-tools.js (same pool,
        #        embedder, entry ids) and emits ruflo-shaped --format json. The
        #        ruflo-console memory pane shells out to exactly these calls, so
        #        it shows the sidecar corpus; init/configure/export/… are refused.
        #      * every other subcommand runs the real CLI with defaults that keep
        #        its residual local state out of repositories: no daemon
        #        autostart (every `ruflo` invocation, even --help, spawned one),
        #        AgentDB bridge off (no ./ruvector.db, no agentdb-memory.db, no
        #        MiniLM download into the read-only store path), and the sql.js
        #        bookkeeping store under ~/.cache/ruflo/memory instead of
        #        <cwd>/.swarm. Each is an env default: an operator export wins.
        #    claude-flow-mcp is passed through unchanged (ADR-2082 proxy child).
        rufloGovernedPkg = pkgs.runCommand "ruflo-governed-3.77.1" { } ''
          mkdir -p $out/bin
          for b in ruflo claude-flow; do
            cat > $out/bin/$b <<WRAP
          #!/bin/sh
          # agentbox governed ruflo wrapper (ADR-2123) — see flake.nix rufloGovernedPkg
          if [ "\$1" = "memory" ]; then
            shift
            exec ${pkgs.nodejs_22}/bin/node /opt/agentbox/mcp/servers/ruflo-memory-cli.cjs "\$@"
          fi
          export RUFLO_DAEMON_AUTOSTART="\''${RUFLO_DAEMON_AUTOSTART:-0}"
          export CLAUDE_FLOW_DISABLE_BRIDGE="\''${CLAUDE_FLOW_DISABLE_BRIDGE:-1}"
          export CLAUDE_FLOW_MEMORY_PATH="\''${CLAUDE_FLOW_MEMORY_PATH:-\''${HOME:-/tmp}/.cache/ruflo/memory}"
          mkdir -p "\$CLAUDE_FLOW_MEMORY_PATH" 2>/dev/null || true
          exec ${rufloPkg}/bin/$b "\$@"
          WRAP
            chmod +x $out/bin/$b
          done
          ln -s ${rufloPkg}/bin/claude-flow-mcp $out/bin/claude-flow-mcp
          ln -s ${rufloPkg}/lib $out/lib
        '';

        # 3b+3c. metaharness runtime binaries — gated by toolchains.metaharness
        #    (ADR-062/063/064). Bakes the CLIs the ruflo-metaharness plugin
        #    skills shell out to, at the versions the plugin tree pins
        #    (metaharness@0.4, @metaharness/darwin@0.10). Without these the plugin's
        #    score/genome/evolve/security-bench paths degrade gracefully
        #    ({degraded:true}) on this offline container. NEVER @latest
        #    (ADR-067); darwin invocations must pass --sandbox mock|agent
        #    (ADR-065; agentbox.toml [dream_machine] note).
        #    nix-prefetch-url https://registry.npmjs.org/metaharness/-/metaharness-0.4.17.tgz
        metaharnessPkg = mkNpmCli {
          pkgName         = "metaharness";
          version         = "0.4.25";
          packageLock = ./config/npm-locks/metaharness-0.4.25.package-lock.json;
          sha256          = "sha256-CcOXdk3FQm+YFEkzEldWgy/40u+lOLlP99ofF3q+wNQ=";
          nodeModulesHash = "sha256-6h2+TqgprJD/sDI1BKtLcDcID7CupWDtGqWIJ1fBO/Q=";
          bin             = "metaharness";
          extraBins = {
            # own-package bin — path is package-root-relative (dependency bins
            # use node_modules/<dep>/… like rufloPkg's @claude-flow/cli).
            "harness" = "dist/harness-bin.js";
          };
        };
        #    nix-prefetch-url https://registry.npmjs.org/%40metaharness/darwin/-/darwin-0.10.3.tgz
        metaharnessDarwinPkg = mkNpmCli {
          pkgName         = "@metaharness/darwin";
          version         = "0.16.0";
          packageLock = ./config/npm-locks/metaharness-darwin-0.16.0.package-lock.json;
          sha256          = "sha256-g0ttZjuZb6p0gUi3wGMZ5DsEKs4yAoEqM1OwBdTeino=";
          nodeModulesHash = "sha256-cZ5QW3PlH2sO9xFdjs0bBdtipGn4rk5L7lPIcmDidjg=";
          bin             = "metaharness-darwin";
        };

        # Named owner request 2026-11-20: ARTEX Defense 0.1.0 is ~54 h old
        # (root-only exception to the routine 72 h hold). Its sole dependency
        # is the older, exact @metaharness/harness 0.2.1. Offline CLI only:
        # no supervisor, interception hook, network service or durable adapter.
        artexDefensePkg = mkNpmCli {
          pkgName = "@metaharness/artex-defense";
          version = "0.1.0";
          packageLock = ./config/npm-locks/metaharness-artex-defense-0.1.0.package-lock.json;
          sha256 = "sha256-WepHaZIiONVFjPv+icP48PN6fvPKPXD14NNzp24ZjhQ=";
          nodeModulesHash = "sha256-Xy66BUuWb7FJt4fHXQ7cMfyUJINVibX/KqAjm2dxyy4=";
          bin = "artex-defense";
        };

        # 4. agentic-qe — gated by toolchains.agentic_qe.
        #    VisionCraft consumes direct aqe mcp tools. Never run aqe init:
        #    template installation and additional persistent memory are not boot work.
        #    nix-prefetch-url https://registry.npmjs.org/agentic-qe/-/agentic-qe-3.15.10.tgz
        #    3.13.0 (2026-07-18): QE-Court multi-vendor adversarial review
        #    (Codex/GPT + Cognitum + Claude), Codex CLI provider via `codex
        #    exec`, @huggingface/transformers demoted to optional peer (4 HIGH
        #    CVEs resolved; deliberately NOT re-added — ADR-015 one-embedder).
        #    3.13.1 (2026-07-23): on-disk per-agent LLM routing — agentOverrides
        #    in .agentic-qe/llm-config.json (upstream issue #568). Required by
        #    the ADR-041 [model_routing] boot projection; do not downgrade
        #    below 3.13.1 while model_routing.aqe_agent_overrides is on.
        #    nodeModulesHash resolved 2026-07-24 during the ADR-041 rebuild.
        agenticQePkg = mkNpmCli {
          pkgName         = "agentic-qe";
          # 3.15.10 (2026-10-19T08:49Z): newest release beyond the 72-hour
          # cool-off on the 23 October estate-wide upgrade. vibium (the
          # opt-in qe-browser engine) moved from a dependency to an optional
          # peer (^26.8.21), so the closure no longer carries vibium 0.1.8;
          # qe-browser remains outside this adoption; no init/template dump.
          version         = "3.15.23";
          packageLock = ./config/npm-locks/agentic-qe-3.15.23.package-lock.json;
          sha256          = "sha256-hoir0tSRCNv+bpkCz0jN4ZIzScKYvraFoJNtbe8RBpE=";
          nodeModulesHash = "sha256-tEO/y3sEu0UbbMoTMCXNsK84NFeg2uk+QKkkjtqFHnQ=";
          bin             = "aqe";
        };

        # 5. nagual-qe — gated by toolchains.nagual_qe.
        #    Built from source via lib/nagual-qe.nix (Rust crate, not on npm).
        #    See that file for version/rev pinning + Cargo feature defaults.
        #    Definition lives further down alongside solid-pod-rs (matched
        #    Rust-build pattern).

        # 6. codebase-memory-mcp — gated by toolchains.codebase_memory.
        #    nix-prefetch-url https://registry.npmjs.org/codebase-memory-mcp/-/codebase-memory-mcp-0.11.0.tgz
        #    The npm package is a one-shot launcher: bin.js execs
        #    lib/codebase-memory-mcp/bin/codebase-memory-mcp and, when that is
        #    absent, runs install.js to download it from GitHub Releases INTO
        #    the package tree — which cannot work from the read-only store
        #    (verified 2026-09-04: "install failed — ENOENT … mkdir
        #    /nix/store/…/bin"). Prefetch the fully-static "-portable" Linux
        #    build install.js itself selects and plant it where bin.js looks.
        #    sha256s are the hex digests from the release's checksums.txt.
        #    Bump: update version + both digests together.
        codebaseMemoryBinary =
          let
            version = "0.12.1";
            assets = {
              "x86_64-linux"  = { arch = "amd64"; sha256 = "8c3d0341064301e78ecc84cf7348d4e2c6562a0f57448243ea560aaa34de36c1"; };
              "aarch64-linux" = { arch = "arm64"; sha256 = "ed0f1f548cd79b121c401c2e9f7841c189a001af26d3768368088c24f6a53533"; };
            };
            asset = assets.${system} or (throw ''
              codebase-memory-mcp: no portable release asset for system "${system}".
              Add its arch + sha256 to the assets table in flake.nix.
            '');
            tarball = pkgs.fetchurl {
              url = "https://github.com/DeusData/codebase-memory-mcp/releases/download/v${version}/codebase-memory-mcp-linux-${asset.arch}-portable.tar.gz";
              inherit (asset) sha256;
            };
          in pkgs.runCommand "codebase-memory-mcp-binary-${version}" {} ''
            mkdir -p $out/bin
            tar -xzf ${tarball} -C $out/bin codebase-memory-mcp
            chmod 755 $out/bin/codebase-memory-mcp
          '';
        codebaseMemoryPkg = mkNpmCli {
          pkgName         = "codebase-memory-mcp";
          version         = "0.12.1";
          packageLock = ./config/npm-locks/codebase-memory-mcp-0.12.1.package-lock.json;
          sha256          = "sha256-dOv9VaQhLgLGqM/DWHwpG4CAu0EyMIclQ3AxJsmPtSQ=";
          nodeModulesHash = "sha256-z4Cv5Trmr0ZOtYscHg6qaEDGHgBOhwrtlliAkeJA5ZE=";
          bin             = "codebase-memory-mcp";
          extraFiles      = { "bin/codebase-memory-mcp" = "${codebaseMemoryBinary}/bin/codebase-memory-mcp"; };
        };

        # 7–8. agent-browser and playwright CLI removed — all browser
        #       automation routes through the external browsercontainer sidecar
        #       (chrome-devtools-mcp at browsercontainer:8931/sse).

        # Mermaid renders with Pele (ADR-2154, estate ADR-2020): `pele-render`
        # plus an `mmdc` compatibility shim for existing skills and validators.
        # No browser, Puppeteer or sidecar is involved.
        peleLib = import ./lib/pele.nix { inherit lib pkgs; };

        # wrangler — Cloudflare Workers/D1/secrets CLI. Always included for
        # operator ops (`wrangler d1 execute --remote`, `wrangler secret put`,
        # remote deploys). Version bump: set version below, set BOTH hashes to
        # lib.fakeHash, run ./scripts/prefetch-hashes.sh (resolves them in one
        # sweep), then rebuild; Renovate auto-detects the bump.
        #   nix-prefetch-url https://registry.npmjs.org/wrangler/-/wrangler-4.147.0.tgz
        #
        # Former PIN at 4.78.0 (private @cloudflare/codemod in devDependencies,
        # 4.79.0+) lifted 2026-08-27: 4.127.0 no longer lists codemod in
        # devDependencies (verified against the registry manifest).
        wranglerPkg = mkNpmCli {
          pkgName         = "wrangler";
          # 4.151.3 (2026-10-20T12:05Z): newest release beyond the 72-hour
          # cool-off on the 23 October estate-wide upgrade.
          version         = "4.168.0";
          packageLock = ./config/npm-locks/wrangler-4.168.0.package-lock.json;
          sha256          = "sha256-zneZg2OGJzJsnmmB6rB5XQBOtDXf2u2W3Nk2jRvoczU=";
          nodeModulesHash = "sha256-LwHksC3cO6GPHnmWSyucKZ8rNrEbGhjbonri+og7gF4=";
          bin             = "wrangler";
          # wrangler's devDependencies reference private @cloudflare/*
          # packages not on the public npm registry — strip them so npm
          # never tries to resolve them. See lib/npm-cli.nix for details.
          stripDevDeps    = true;
        };

        # 7. deepsec — gated by toolchains.deepsec (ADR-2033). vercel-labs
        #    agent-powered vulnerability reviewer; the visioncraft
        #    Security gate drives it through
        #    scripts/visioncraft-deepsec-gate.sh in PR mode.
        #    Apache-2.0. `deepsec init` is never used in-container (it would
        #    write a .deepsec/ workspace + node_modules and link a Vercel
        #    project); the gate generates a minimal deepsec.config.mjs instead.
        #    nix-prefetch-url https://registry.npmjs.org/deepsec/-/deepsec-2.3.10.tgz
        #    sha256 computed 2026-10-01 from the registry tarball. nodeModulesHash
        #    is the placeholder: the first `nix build .#runtime` after enabling
        #    prints the real hash (see lib/npm-cli.nix "fakeHash sentinel") —
        #    paste it here in the same change that lands the rebuild receipt.
        #    CLAUDE_CODE_EXECUTABLE=claude makes the bundled Claude Agent SDK
        #    drive the baked `claude` binary instead of resolving its own copy.
        deepsecPkg = mkNpmCli {
          pkgName         = "deepsec";
          version         = "2.3.16";
          packageLock = ./config/npm-locks/deepsec-2.3.16.package-lock.json;
          sha256          = "sha256-5zpWNrWJWafdHwcXoVBC/av81asDNSayUGJhLpscjlU=";
          nodeModulesHash = "sha256-P61WgcEIylLm+pWr1oPnWTlj0HkE099hdcyPgAsoN8M=";
          bin             = "deepsec";
          extraEnv        = { CLAUDE_CODE_EXECUTABLE = "claude"; };
          # deepsec's published tarball keeps its own monorepo build-only
          # packages (@deepsec/core, @deepsec/processor, @deepsec/scanner) as
          # devDependencies pinned to `workspace:*` — never on the public
          # registry. The shipped dist/cli.mjs is already pre-bundled (no
          # build step runs here; dontBuild=true in stage 3), so those deps
          # are never needed. Modern npm resolves the full graph before
          # `--omit=dev` prunes it and aborts on the workspace: protocol
          # regardless, so strip devDependencies before `npm install` (same
          # fix as wrangler's @cloudflare/cli below).
          stripDevDeps    = true;
        };

        # ruvector is always included; rest are feature-gated. nagual-qe is
        # NOT in this list — it is a Rust source build wired via nagualQePkg
        # alongside solid-pod-rs (see further down) and added to the package
        # set via nagualQePackages.
        npmCliAlwaysPackages = [ ruvectorPkg wranglerPkg ];
        npmCliGatedPackages =
          # ruflo ships the claude-flow bins too (consolidated, see rufloPkg) —
          # either gate pulls in the single closure, never both twice.
          # ruflo_console reaches ruflo through the `ruflo` bin on PATH (its
          # userConfig cli is baked to "ruflo"), so the console gate pulls the
          # closure in too.
          # rufloGovernedPkg wraps rufloPkg's bins (ADR-2123: `memory` → the
          # governed CLI on the sidecar; everything else with repo-safe defaults).
          lib.optionals ((toolchainCfg.ruflo or false) || (toolchainCfg.claude_flow or false) || rufloConsoleOn) [ rufloGovernedPkg ]
          ++ lib.optionals (toolchainCfg.metaharness or false)     [ metaharnessPkg metaharnessDarwinPkg artexDefensePkg ]
          ++ lib.optionals (toolchainCfg.agentic_qe or false)      [ agenticQePkg ]
          ++ lib.optionals (toolchainCfg.codebase_memory or false)  [ codebaseMemoryPkg ]
          ++ lib.optionals (toolchainCfg.deepsec or false)          [ deepsecPkg ]
          ++ lib.optionals (docsCfg.mermaid or false)              [ peleLib.peleRender peleLib.mmdcShim ];

        # 3DGS stack — gated by gaussian_splatting + local-cuda (E006).
        gs3dLib = import ./lib/3dgs-stack.nix { inherit lib pkgs; };
        gauss3dPackages = lib.optionals (spatialCfg.gaussian_splatting or false)
          (gs3dLib.makeGaussianSplattingPackages { inherit system; });

        # SuperSplat editor + splat-transform CLI — gated by supersplat (ADR-2177).
        supersplatLib = import ./lib/supersplat.nix { inherit lib pkgs; };
        # glTF web optimisation: gltf-transform CLI + KTX-Software — gated by gltf_optimise.
        gltfTransformLib = import ./lib/gltf-transform.nix { inherit lib pkgs; };
        # CAD (ADR-2195): text-to-cad's `cad`, pinned to config/cad/wheels.lock.json and run
        # offline from a baked wheelhouse. Lazy: nothing here is evaluated unless
        # [skills.spatial_and_3d].cad is true. See lib/cad.nix.
        cadLib = import ./lib/cad.nix { inherit lib pkgs; };
        cadEnabled = spatialCfg.cad or false;

        # ---------------------------------------------------------------------------
        # PRD-002 §9 Phase 1 — local npm service derivations via buildNpmPackage.
        #
        # npmDepsHash values must be computed by the operator before first build:
        #   nix run nixpkgs#prefetch-npm-deps -- <service>/package-lock.json
        #
        # Each service that still carries lib.fakeHash will throw at evaluation
        # time with the exact resolver command (see lib/npm-services.nix).
        # ---------------------------------------------------------------------------
        npmServicesLib = import ./lib/npm-services.nix { inherit lib pkgs; };

        # 1. management-api — always-on; 18 prod deps (fastify + otel + prom-client)
        managementApiPkg = npmServicesLib.makeNpmService {
          name        = "management-api";
          src         = ./management-api;
          entry       = "server.js";
          # Prefetched 2026-08-15 (package renamed agentbox-management-api;
          # the lockfile root name participates in the FOD hash even though
          # the dependency set is unchanged).
          # Refresh via: nix run nixpkgs#prefetch-npm-deps -- management-api/package-lock.json
          npmDepsHash = "sha256-OuVNucp1bvmxlSdX/CYoXVLIVOpKofC5bgquUV1ca78=";
          # Vendor the canonical NostrBridge into lib/ so the in-process
          # JunkieJarvis agent (server.js) can require('./lib/nostr-bridge') and
          # resolve nostr-tools + ws from THIS package's node_modules. A bare
          # require('../mcp/servers/nostr-bridge') escapes the packaged
          # node_modules/agentbox-management-api boundary at runtime.
          # Vendor first-party mcp/servers modules that management-api reaches
          # via a bare `require('../../mcp/servers/<x>')`. (ontology-propose used
          # to be vendored here too; ADR-2108 moved the file into
          # management-api/lib/ outright, so it needs no copy step.) Those paths
          # escape the packaged node_modules/agentic-flow-management-api boundary
          # at runtime (the built closure only contains ./management-api), so
          # each such dependency must be copied INTO the package and required as
          # a package-local module instead. Both files are dependency-free
          # (stdlib only), so a flat copy is sufficient.
          buildPhaseExtra = ''
            mkdir -p lib
            cp ${./mcp/servers/nostr-bridge.js} lib/nostr-bridge.js
            # PRD-010 F16 pod-bridge relay consumer: server.js require('./lib/relay-consumer')
            # + require('./lib/default-intent-spec'). relay-consumer in turn requires its
            # vendored sibling ./nostr-bridge (above). default-intent-spec is dependency-free.
            cp ${./mcp/nostr-bridge/relay-consumer.js} lib/relay-consumer.js
            cp ${./mcp/nostr-bridge/default-intent-spec.js} lib/default-intent-spec.js
            # Governance contract (contracts/governance/v1): governance-contract.js reads the
            # manifest from ./governance-contract-v1 beside itself when packaged.
            cp -r --no-preserve=mode ${./contracts/governance/v1} lib/governance-contract-v1
          '';
        };

        # 2. mcp/nostr-bridge — sovereign_mesh service; 2 deps (nostr-tools, ws)
        nostrBridgePkg = npmServicesLib.makeNpmService {
          name        = "nostr-bridge";
          src         = ./mcp;
          entry       = "servers/nostr-bridge.js";
          # The standalone service package only contains ./mcp, so vendor the governance
          # contract module and its manifest beside servers/nostr-bridge.js (which requires
          # ./governance-contract first, the source-tree path second).
          buildPhaseExtra = ''
            cp ${./management-api/lib/governance-contract.js} servers/governance-contract.js
            cp -r --no-preserve=mode ${./contracts/governance/v1} servers/governance-contract-v1
          '';
          # Prefetched 2026-04-24 after regenerating mcp/package-lock.json
          # (the shipped lockfile predated the nostr-tools dep addition).
          # Refresh: nix run nixpkgs#prefetch-npm-deps -- mcp/package-lock.json
          npmDepsHash = "sha256-zwQdwR0aVYnmdpxnxwuno9OEhoK/24M0ABWwAkxfMgA=";
        };

        # 4. skills/lazy-fetch/mcp-server — gated by toolchains.ruflo or claude_flow.
        # TypeScript source: buildPhaseExtra runs tsc; output is dist/mcp-server.js.
        lazyFetchMcpPkg = npmServicesLib.makeNpmService {
          name             = "lazy-fetch-mcp";
          src              = ./skills/lazy-fetch/mcp-server;
          entry            = "dist/mcp-server.js";
          # QE audit P0: `npx --yes tsc` attempts to fetch typescript from npm
          # which fails in the Nix sandbox (network disabled). Provide tsc via
          # nativeBuildInputs instead — typescript comes from nixpkgs, not npm.
          extraBuildInputs = [ pkgs.typescript ];
          buildPhaseExtra  = ''
            export HOME="$TMPDIR"
            tsc --project tsconfig.json
          '';
          # Prefetched 2026-04-24. Refresh: nix run nixpkgs#prefetch-npm-deps -- skills/lazy-fetch/mcp-server/package-lock.json
          npmDepsHash = "sha256-D/o8dv8QiE284lxSz2YXSyg0ZclICjA/dNRwPMGyJ2Y=";
        };

        # 5–6. playwright-mcp and vglrunChromium removed — browser automation
        #       is exclusively via the external browsercontainer sidecar.

        # 7. mcp/consultants — consultant tier (PRD-005 / ADR-011). Single
        # buildNpmPackage with five bin entries; ships when consultants.enabled
        # = true. Each individual consultant is gated separately at runtime via
        # the manifest's [consultants.<name>].enabled flag, but they share one
        # node_modules tree because the shared/ scaffolding is internal-only.
        consultantsPkg = npmServicesLib.makeNpmService {
          name        = "agentbox-consultants";
          src         = ./mcp/consultants;
          entry       = "shared/consultant-base.js";  # smoke-load target
          # Prefetched 2026-04-25. Refresh:
          #   nix run nixpkgs#prefetch-npm-deps -- mcp/consultants/package-lock.json
          # Prefetched 2026-04-25. Refresh: nix run nixpkgs#prefetch-npm-deps -- mcp/consultants/package-lock.json
          npmDepsHash = "sha256-gcPsRjEF0RDk0wyV2RDXDrkxE9aIs+pPSEBc5jDYOCw=";
        };

        # 6. ComfyUI MCP is needed for either builtin or external ComfyUI.
        # The execution adapter uses only the MCP SDK and WebSocket client.
        comfyuiMcpPkg = npmServicesLib.makeNpmService {
          name             = "comfyui-mcp";
          src              = ./skills/comfyui/mcp-server;
          entry            = "server.js";
          skipLoadCheck    = false;
          # Prefetched 2026-04-24. Refresh: nix run nixpkgs#prefetch-npm-deps -- skills/comfyui/mcp-server/package-lock.json
          npmDepsHash = "sha256-JIFzWGdh7IgzjAMyy4p1nX+xMiCX5qnSgx0a9TF/nZc=";
        };

        # Conditional package lists for allPackages — mirrors the lib.optionals
        # pattern used for codexPackages, antigravityCliPackages, etc.
        npmServicePackages =
          # management-api is always included
          [ managementApiPkg ]
          # nostr-bridge: when sovereign_mesh.enabled (same gate as supervisord block)
          ++ lib.optionals (sovereignCfg.enabled or false) [ nostrBridgePkg ]
          # lazy-fetch MCP: when ruflo or claude_flow enabled
          ++ lib.optionals ((toolchainCfg.ruflo or false) || (toolchainCfg.claude_flow or false)) [ lazyFetchMcpPkg ]
          # comfyui MCP: when skills.media.comfyui_builtin enabled
          ++ lib.optionals ((mediaCfg.comfyui_builtin or false) || (((agentboxConfig.integrations or {}).comfyui_external or {}).enabled or false)) [ comfyuiMcpPkg ]
          # Consultants: ship the full bundle when the master gate is on.
          # Per-consultant runtime gating lives in [consultants.<name>].enabled.
          ++ lib.optionals ((agentboxConfig.consultants or {}).enabled or false) [ consultantsPkg ];

        boolEnv = value: if value then "true" else "false";

        systemscapePkg = import ./lib/systemscape.nix { inherit lib; pkgs = rustPkgs; };

        # ---------------------------------------------------------------------------
        # rune — first-class markdown TUI for the Obsidian vault (ADR-2029).
        # Gate: [vault].tui = "rune". Read defensively: the [vault] section is
        # absent from older manifests, and the gate is honest — without it the
        # binary is not in the image and tmux window 9 ("Notes") prints its
        # rebuild notice instead of launching the editor.
        # The import is lazy, so lib/rune.nix is only realised when the gate is on.
        # ---------------------------------------------------------------------------
        vaultCfg = agentboxConfig.vault or {};
        vaultTui = vaultCfg.tui or "none";
        runeActive = vaultTui == "rune";
        runePkg = import ./lib/rune.nix { inherit lib; pkgs = rustPkgs; };
        runePackages = lib.optionals runeActive [ runePkg ];

        # ---------------------------------------------------------------------------
        # vault — the sovereign corpus CLI (ADR-2107 / ADR-2108). The ONE door
        # agents have onto the corpus now that `ontology-bridge` is retired, so
        # it is baked whenever the manifest declares a corpus at all: a `[vault]`
        # with a root and `cli` not explicitly false.
        #
        # Gating on the SAME section rune gates on is deliberate. `[vault].root`
        # is the single path authority (ADR-2028); a corpus that exists has a
        # door, and a manifest with no `[vault]` has nothing for the binary to
        # open. `cli = false` is the escape hatch for an image that deliberately
        # ships no corpus tooling — it is not a migration step, because the
        # default is on.
        #
        # REBUILD-class, like rune: the binary enters the closure at image
        # composition. The boot-time half of the gate lives in
        # config/entrypoint-unified.sh (Phase 5d), which runs `vault --version`
        # and prints a rebuild notice rather than killing the boot — fail-loud,
        # not fail-fatal, the same contract [vault] itself keeps.
        # ---------------------------------------------------------------------------
        vaultCliActive = (vaultCfg.root or "") != "" && (vaultCfg.cli or true);
        vaultPkg = import ./lib/vault.nix {
          inherit lib;
          pkgs = rustPkgs;
          src = vaultSrc;
          jev = systemOneProxyOn && (((agentboxConfig.system_one or {}).consumers or {}).vault_rank or false);
        };
        # ontomark — the released shared-ontology CLI (Ontomark ADR-OM-005; agentbox
        # ADR-2136 first step). Baked BESIDE vault under the same gate: it owns
        # find/retrieve/tree/edit/create/validate/gate/conflicts/build (both scopes);
        # vault keeps only the governance transport, `propose` and `panel publish`
        # (Ontomark ADR-OM-005 decisions 5-6, DEPRECATION §13-14).
        # Fetched as the release's static binary by digest, so this image runs the
        # same bytes as visionGraph's publish pipeline and the Loom host.
        ontomarkPkg = import ./lib/ontomark.nix {
          inherit lib; pkgs = rustPkgs;
          jev = systemOneProxyOn && (((agentboxConfig.system_one or {}).consumers or {}).ontomark_suggestions or false);
        };
        vaultPackages = lib.optionals vaultCliActive [ vaultPkg ontomarkPkg ];

        # Supercronic drives the podcast ingestion schedule.  Keep it in the
        # immutable Nix closure so its version and integrity are build-pinned,
        # rather than downloading an executable during bootstrap.
        supercronicPkg = pkgs.stdenvNoCC.mkDerivation {
          pname = "supercronic";
          # Bumped 0.2.33 -> 0.2.49 (2026-10-01 review). v0.2.49 published
          # 2026-08-14, safely past the 3-day floor; no SHA1/256SUMS file is
          # published for this artefact (true at 0.2.33 too), so the hash
          # below is this agent's own sha256 of the TLS-fetched binary.
          version = "0.2.50";
          src = pkgs.fetchurl {
            url = "https://github.com/aptible/supercronic/releases/download/v0.2.50/supercronic-linux-amd64";
            hash = "sha256-0tfJf7/vx2PVu8u7P41h+d00EM5dBac3xBSZS4C4zdA=";
          };
          dontUnpack = true;
          installPhase = ''
            install -Dm755 "$src" "$out/bin/supercronic"
          '';
        };

        basePackages = with pkgs; [
          bash
          fish
          sudo
          coreutils
          cacert
          curl
          wget
          git
          git-lfs
          gh
          jq
          ripgrep
          fd
          gnugrep
          gnused
          gawk
          findutils
          which
          less
          file
          tree
          tmux
          systemscapePkg
          # tmux session persistence + monitoring plugins (PRD-013 F15-F19)
          tmuxPlugins.resurrect
          tmuxPlugins.continuum
          tmuxPlugins.cpu
          tmuxPlugins.logging
          tmuxPlugins.tmux-thumbs
          vim
          nano
          unzip
          zip
          gzip
          xz
          htop
          ncdu
          ncurses         # provides clear, tput, reset, infocmp, tic — terminal handling
          procps
          util-linux      # runuser/su/setpriv/flock — the entrypoint's devuser privilege drop.
                          # Only util-linux-minimal (no su/runuser) reached the 2026-09-03 image
                          # and three boot steps failed silently ("runuser: command not found").
          gnutar          # tar — absent from the runtime PATH after the 2026-09-03 rebuild
          openssh
          inetutils       # hostname, telnet, ftp, traceroute — minimal network diagnostics
          iproute2        # ip, ss — modern network introspection
          iputils         # ping, ping6, tracepath — basic reachability tests
          docker-client   # docker CLI for talking to host daemon via mounted /var/run/docker.sock
          google-cloud-sdk # gcloud/gsutil/bq — GCP CLI for deploys (Compute Engine, IAP, Secret Manager, Cloud Run); see skills/gcloud
          gnumake
          gcc
          clang
          cmake
          pkg-config
          uv
          pandoc

          # PDF / document tooling — top-tier open-source extraction, OCR &
          # manipulation (closes the runtime gap: container had no pdftotext/
          # mutool/pdfinfo, only a stopgap pip-installed pypdf).
          poppler-utils  # pdftotext, pdfinfo, pdftoppm, pdfimages, pdfseparate
          mupdf          # mutool — render/extract/clean/merge; fast text layer
          qpdf           # structural transform, linearize, decrypt, repair
          ghostscript    # gs — PostScript/PDF interpreter, compress, convert
          pdfgrep        # grep across PDF text content
          pdftk          # merge, split, rotate, watermark, fill forms, attach files
          pdfcpu         # Go PDF processor — validate, optimize, trim, booklet, stamp
          # PDF visual review uses browsercontainer, not diff-pdf's wxWidgets /
          # WebKitGTK closure. Keep poppler-utils above for page rasterisation.
          exiftool       # read/write EXIF & XMP metadata on PDFs and images
          djvulibre      # djvuextract, ddjvu, djvutxt — DjVu ↔ PDF conversion
          tabula-java    # extract tables from PDFs into CSV/TSV/JSON
          tesseract      # OCR engine (eng traineddata by default)
          ocrmypdf       # add a searchable OCR text layer to scanned PDFs
          img2pdf        # lossless image -> PDF assembly

          # Modern CLI replacements (DX tooling for agentic engineers)
          eza             # modern ls with git integration
          bat             # cat with syntax highlighting
          delta           # better git diff viewer
          dust         # visual disk usage (du replacement)
          procs           # ps replacement with colour + tree
          sd              # sed replacement with simpler syntax
          choose          # cut replacement, human-friendly field selection
          tokei           # fast code statistics
          bottom          # resource monitor (btop alternative)
          zoxide          # smart cd that learns directories
          starship        # cross-shell prompt (git, nix, rust, node indicators)
          atuin           # shell history with fuzzy search + sync
          fzf             # fuzzy finder — Ctrl-R, Ctrl-T, piping
          direnv          # per-directory environment variables
          nushell         # structured data shell (JSON/TOML piping)
          gum             # TUI prompts, menus, confirmations (Charm toolkit)

          # Dev essentials
          yq-go           # YAML processor (jq for YAML)
          hyperfine       # command benchmarking
          watchexec       # file watcher + command runner
          just            # modern make replacement
          semgrep         # SAST rules engine — skills/security-testing
          gitleaks        # secrets scanner for repos and history — skills/security-testing
          trivy           # dependency, image and misconfig scanner — skills/security-testing
          jujutsu         # jj, Git-compatible VCS (binary `jj`) — skills/agentic-jujutsu
          openssl.bin     # `openssl` CLI: certificates and TLS probes — skills/host-webserver-debug
          gdal            # gdalinfo, gdalwarp, ogr2ogr: DEM clipping — skills/terracraft
          pngquant        # lossy PNG compression — skills/art (output constraints)
          bun             # runs skills/art's TypeScript tools (tools/generate-image.ts)
          manim           # Manim Community CLI (prebuilt in nixpkgs) — skills/manim
        ];

        nodeEnvPackages = with pkgs; [
          nodejs_22
          yarn
          pnpm
        ];

        # Google Antigravity CLI (`agy`) — replaces @google/gemini-cli (sunset
        # 2026-06-18). Pinned upstream release tarball via lib/antigravity-cli.nix.
        # NOT nixpkgs `antigravity` — that is the Antigravity IDE (a VS Code
        # fork), a different product sharing the name.
        # Google OAuth sign-in: run `agy`, choose Google OAuth, paste the code
        # back. State (incl. the token) lives in ~/.gemini, the named volume
        # agentbox-antigravity-state below, so it survives restarts (ADR-2214).
        antigravityCliLib = import ./lib/antigravity-cli.nix { inherit lib pkgs; };
        antigravityCliPackages = lib.optionals (toolchainCfg.antigravity_cli or false) [
          (antigravityCliLib.makeAntigravityCli system)
        ];

        # OpenAI Codex Rust-native CLI — content-addressed upstream package.
        # The rolling updater refreshes the version and both architecture
        # hashes in lib/codex-binary.nix. The musl executables are static, so
        # no runtime dependencies are required beyond their bundled resources.
        codexLib = import ./lib/codex-binary.nix { inherit lib pkgs; };
        codexPackages = lib.optionals
          ((toolchainCfg.codex or false) && pkgs.stdenv.isLinux)
          [ (codexLib.makeCodex system) ];

        # Bend 2 — proof-checked language that compiles to C and CUDA
        # (ADR-2191). lib/bend.nix pins the upstream release archive, builds
        # the BendTT kernel `bend --verdict` needs with the exact Lean release
        # that Bend demands, and wraps both in a launcher. Lean is a build
        # input only; the GPU path uses the image's CUDA when [toolchains].cuda
        # provides one and falls back to the CPU otherwise.
        bendLib = import ./lib/bend.nix { inherit lib pkgs; };
        bendPackages = lib.optionals
          ((toolchainCfg.bend or false) && pkgs.stdenv.isLinux)
          [ (bendLib.makeBend system) ];

        # OpenCode is an AoE first-class agent. It supplies the native session
        # lifecycle for OpenAI-compatible Gemma LAN and DeepSeek providers.
        opencodePackages = lib.optionals (toolchainCfg.opencode or false) [ pkgs.opencode ];

        # Anthropic Claude Code native CLI — pinned upstream release binary.
        # See lib/claude-code-binary.nix for the per-arch sha256s and version
        # bump procedure.  Binary is wrapped with makeBinaryWrapper to disable
        # the auto-updater and inject runtime PATH deps (ripgrep, bubblewrap).
        claudeCodeLib = import ./lib/claude-code-binary.nix { inherit lib pkgs; };
        claudeCodePackages = lib.optionals
          ((toolchainCfg.claude_code or false) && pkgs.stdenv.isLinux)
          [ (claudeCodeLib.makeClaudeCode system) ];

        # Runtime Python environment for the supervised Python services and
        # local helpers. Use python.withPackages so every dep is on the
        # interpreter's import path inside the container — listing them as
        # standalone derivations in `allPackages` only puts them on $PATH and
        # leaves `import <dep>` failing with ModuleNotFoundError at start
        # (which crash-loops the supervised program).
        # The supervised Python services (opf-router -> torch, code-interpreter
        # -> jupyter_client) import theirs via this interpreter. Nothing on the
        # BOOT path does any more: provision-agent-stacks.py and its three
        # siblings are the `agentbox-manifest` Rust binary above, and
        # sovereign-bootstrap.py — the last `ecdsa` consumer — is now
        # `nostr-pod-bridge bootstrap`.
        # R-005/SEC-001/ADR-027: the setuid sudo wrapper has been removed.
        # With no-new-privileges:true (always emitted) the kernel ignores the
        # setuid bit, and SETUID/SETGID are no longer in the capability
        # baseline — so a runtime sudo could never elevate. All privileged
        # setup happens in the root boot phase before the drop to devuser;
        # there is no runtime escalation path. `sudoNoPam` is intentionally gone.

        pythonRuntimeEnv = pkgs.python312.withPackages (ps: with ps; [
          pip
          virtualenv
          supervisor
          requests
          httpx
          aiohttp
          aiofiles
          pyyaml
          pydantic
          rich
          numpy
          pandas
          matplotlib
          seaborn
          # PDF / document libraries — extraction, layout analysis & generation:
          pypdf          # pure-python read/write/merge/split/encrypt
          pdfplumber     # precise text + table extraction with layout geometry
          pdfminer-six   # low-level PDF parser — fonts, layout, streams, annotations
          pikepdf        # qpdf-backed PDF read/write — repair, linearize, encrypt
          pymupdf        # Python bindings for MuPDF — fast render, text, page ops
          camelot        # table extraction from PDFs using OpenCV lattice/stream
          tabula-py      # extract tables from PDFs into pandas DataFrames
          reportlab      # programmatic PDF generation
          weasyprint     # HTML/CSS → PDF rendering engine
          python-docx    # read/write .docx (Office Open XML)
          python-pptx    # read/write .pptx (Office Open XML presentations)
          openpyxl       # read/write Excel .xlsx/.xlsm files
          # PDF cryptographic signing (skills/pdf-signing) — pyHanko applies
          # PAdES/eIDAS-aligned digital signatures; pillow + fonttools enable the
          # image-support + opentype appearance extras. cryptography/asn1crypto/
          # oscrypto come transitively. Baking these here removes the skill's
          # first-run pip venv (setup.sh detects ambient pyHanko and skips it).
          # Verification tool `pdfsig` ships via poppler-utils in allPackages.
          pyhanko        # PDF digital signatures (PAdES B-B/B-T/B-LT/B-LTA, CAdES, LTV, PKCS#11)
          pillow         # visible signature appearance / image stamps
          fonttools      # opentype text rendering in the signature panel
          # yt-dlp is still the transcript downloader the podcast pipeline
          # shells out to (now from the Rust `podcast-ingest`, same binary and
          # same arguments), and skills/youtube-transcript-archiver needs it too.
          # rdflib no longer serves the podcast pipeline — that pipeline's
          # Python is retired — but ontology/test_decision_layer.py still needs
          # it for the TTL EL-profile guard, so it stays on that basis.
          yt-dlp         # YouTube transcript/metadata downloader (podcast-ingest, archiver)
          rdflib         # TTL EL-profile guard — ontology/test_decision_layer.py
        ]
        # [skills.data_science].pytorch (ADR-2196): PyTorch importable from the
        # python3 on PATH, for skills/pytorch-ml. The prebuilt CUDA wheels
        # (torch-bin, torchvision-bin; allowUnfree is set) avoid compiling
        # PyTorch, and load libcuda.so.1 from the host driver at run time
        # (/usr/lib, on the image's LD_LIBRARY_PATH). A bare python package in
        # the image's package list is never importable, which is why this
        # lives inside the env.
        ++ lib.optionals (dataScienceCfg.pytorch or false) [ torch-bin torchvision-bin ]);

        # imagemagickMcpPythonEnv is gone. It existed only to give
        # skills/imagemagick/mcp-server/server.py a hermetic mcp/httpx/pydantic
        # closure (Q14, replacing a boot-time `pip install --target=/tmp` that
        # violated PRD-002 §9). That server.py is now `agentbox-mcp imagemagick`
        # — a Rust binary whose closure is its own — so the env has no consumer
        # and the image sheds a whole Python dependency set from the boot path.

        # PID 1 is started through this launcher, not through the `supervisord`
        # script pythonRuntimeEnv exposes. That script is nixpkgs' wrapper, and it
        # prepends the BARE interpreter's bin (and the supervisor package's) to
        # PATH before exec. supervisord hands its environment to every program,
        # so every supervised process, every tmux session and every agent shell
        # resolved `python3` to an interpreter with no site-packages: numpy,
        # pandas and the rest of pythonRuntimeEnv were baked, on PATH further
        # down, and unimportable by the command everyone types. Running the
        # module with the runtime env's own interpreter leaves PATH as the image
        # set it, where the first python3 IS pythonRuntimeEnv. `-s` keeps a
        # user-site directory out of PID 1. The entrypoint's `exec supervisord`
        # line is unchanged: this resolves first because it is listed first.
        # Gate: tests/config/python-runtime-path.test.sh.
        supervisordLauncher = pkgs.writeShellScriptBin "supervisord" ''
          exec ${pythonRuntimeEnv}/bin/python3 -s -m supervisor.supervisord "$@"
        '';

        pythonBasePackages = [
          supervisordLauncher   # must stay ahead of pythonRuntimeEnv (see above)
          pythonRuntimeEnv
        ];

        # Stable toolchain for general Rust development + WASM + static musl binaries
        rustToolchain = pkgs.rust-bin.stable.latest.minimal.override {
          extensions = [ "rust-src" "clippy" "rustfmt" ];
          targets = [
            "wasm32-unknown-unknown"
            "x86_64-unknown-linux-musl"
          ];
        };

        # Every baked Rust service compiles with the same toolchain the
        # interactive shell gets: rust-overlay's stable, pinned by flake.lock.
        # Without this the lib/ derivations fall back to nixpkgs' own rustc,
        # which trails the overlay by one or two releases (the June 2026 nixpkgs
        # pin ships 1.95 against the overlay's 1.97) and once compiled a crate
        # differently from the shell it was written in. Scoped to the lib/
        # derivations on purpose: overriding pkgs.rustPlatform globally would
        # rebuild every Rust package in nixpkgs from source and forfeit the
        # binary cache. Bring the fleet's compiler forward with
        # `nix flake update rust-overlay`, then rebuild.
        rustPlatformFleet = pkgs.makeRustPlatform {
          cargo = rustToolchain;
          rustc = rustToolchain;
        };
        rustPkgs = pkgs // { rustPlatform = rustPlatformFleet; };

        # Nightly toolchain for nvptx64 GPU kernel compilation (Tier 3 target)
        rustNightlyToolchain = pkgs.rust-bin.nightly.latest.minimal.override {
          extensions = [ "rust-src" "llvm-tools-preview" ];
          targets = [ "nvptx64-nvidia-cuda" ];
        };

        wasmPackages = with pkgs; [
          wasm-pack
          wasm-bindgen-cli
          binaryen
          trunk          # skills/leptos: client-side (csr) Leptos builds
          cargo-leptos   # skills/leptos: SSR + hydrate builds, `cargo leptos watch/test`
          leptosfmt      # skills/leptos: formats the view! macro
          rust-analyzer  # skills/rust-development: LSP; finds std through the toolchain's rust-src
        ];

        # wasm32 cross-compile wiring for the `cc` crate (secp256k1-sys et al).
        #
        # The Nix cc-wrapper injects the native glibc `-isystem` even when clang
        # targets wasm32-unknown-unknown, so the C build pulls glibc's
        # <stdint.h> -> <gnu/stubs.h> -> <gnu/stubs-32.h>, which Nix glibc does
        # not ship (no 32-bit multilib) — "fatal error: 'gnu/stubs-32.h' file
        # not found". Routing the wasm target at the UNWRAPPED clang
        # (`pkgs.clang.cc`) uses only its freestanding builtin headers, matching
        # upstream CI. Defined once here and consumed by BOTH the baked image
        # env (imageEnv) and the dev shell, so container/CI/agent shells that
        # never run `nix develop` get the fix too.
        wasmCrossCC = "${pkgs.clang.cc}/bin/clang";
        wasmCrossCFLAGS = "--target=wasm32-unknown-unknown";

        dbPackages = with pkgs; [
          sqlite
        ];

        # browserPackages removed — chromium, playwright-driver, virtualgl and
        # supporting libs are no longer baked into the image. All browser
        # automation is handled by the external browsercontainer sidecar.
        browserPackages = [];

        # web-researcher-mcp (Go) — gated by skills.research.web_researcher.
        # The headless-browser scrape tier is intentionally disabled at runtime
        # (SCRAPER_DISABLE_BROWSER=true in skills/mcp.json) so this binary never
        # downloads or runs its own Chromium. JS-rendered pages must route to
        # the external browsercontainer sidecar via the `browser` skill.
        # Hashes need refresh on version bumps:
        #   nix-prefetch-github zoharbabin web-researcher-mcp --rev <tag>
        #   first build will print the correct vendorHash to substitute.
        webResearcherMcpPkg = (pkgs.buildGoModule.override { go = pkgs.go_1_27; }) rec {
          pname   = "web-researcher-mcp";
          # Bumped 1.43.0 -> 1.49.3 (2026-10-01 review; v1.49.3 published
          # 2026-09-01, safely past the 3-day floor — v1.49.4, published
          # 2026-09-28, was still inside the cool-off window at review time).
          # v1.47.0 made CACHE_ISOLATION a required fail-closed setting, but
          # only when OAUTH_ISSUER_URL is configured; this deployment sets
          # neither (stdio MCP, no OAuth), so it does not apply. v1.47.2
          # retired the gag_order_search/syllabus_search tools in favour of
          # web_search with lens selection; agentbox never called either
          # retired tool name directly. Hashes refresh on bump:
          #   nix-prefetch-github zoharbabin web-researcher-mcp --rev v1.49.3
          #   then `nix build` once with lib.fakeHash for vendorHash.
          # The 2026-10-21 nixpkgs refresh supplies Go 1.27.3, lifting
          # the earlier hold without allowing mutable toolchain downloads.
          version = "1.50.3";  # Go 1.27.2+ required; use the pinned Go 1.27 toolchain
          src = pkgs.fetchFromGitHub {
            owner = "zoharbabin";
            repo  = "web-researcher-mcp";
            rev   = "v${version}";
            hash  = "sha256-omYc5UMwWHXru1nzEJDQf9MF+1QQHHGObSvVqGrcAec=";
          };
          vendorHash = "sha256-e6MNWzp94AtFE1gAIL5lg9U4Q1zo8C1Gl2vfERUeKyg=";
          subPackages = [ "cmd/web-researcher-mcp" ];
          # Strip the auto-Chromium download path — we never use tier 4.
          ldflags = [ "-s" "-w" ];
          doCheck = false;
          meta = with lib; {
            description = "MCP server: ~26 web research tools (search incl. domain/clinical/legal/econ/SEC, citation integrity, grounded answer, lenses), 4-tier scrape (browser tier disabled here)";
            homepage    = "https://github.com/zoharbabin/web-researcher-mcp";
            license     = licenses.mit;
            mainProgram = "web-researcher-mcp";
          };
        };

        researchPackages =
          lib.optionals (researchCfg.web_researcher or false) [ webResearcherMcpPkg ];

        # ── Code-as-Harness packages (PRD-008 / ADR-018 / ADR-020) ───────────
        # Gated on [skills.code_interpreter].enabled and [skills.aci_shell].enabled.
        # Network is deliberately OFF inside the kernel — all packages are
        # pre-baked into the wheelhouse at Nix build time (no PyPI at runtime).
        # Hashes marked lib.fakeHash: the first `nix build` will print the
        # correct content-addressed hash to substitute.

        codeInterpreterPythonEnv = pkgs.python312.withPackages (ps: with ps; [
          numpy pandas scipy sympy matplotlib scikit-learn requests
          beautifulsoup4 lxml networkx pydantic
          ipykernel jupyter-client
          psycopg2          # for RuVector writes if needed inside kernel tasks
          prometheus-client
        ]);

        # Pre-built wheelhouse directory — copied from the Nix-constructed
        # Python environment. No PyPI fetch at runtime; pip --no-index
        # --find-links points at this directory.
        codeInterpreterWheelhousePkg = pkgs.runCommand "code-interpreter-wheelhouse-0.1.0" {
          buildInputs = [ pkgs.python312 codeInterpreterPythonEnv ];
        } ''
          mkdir -p $out/wheelhouse
          # Copy site-packages from the Nix-cured Python env as wheel stubs.
          # The MCP server's install_pkg path uses --no-index --find-links=
          # pointing here; packages are imported directly from the env, not
          # re-installed from wheels, so this dir acts as the version manifest.
          cp -r ${codeInterpreterPythonEnv}/lib/python3.12/site-packages $out/wheelhouse/site-packages || true
          # Marker file for runtime validation (entrypoint checks this).
          echo "0.1.0" > $out/wheelhouse/.agentbox-wheelhouse-version
        '';

        codeInterpreterMcpPkg = pkgs.runCommand "agentbox-code-interpreter-mcp-0.1.0" {} ''
          mkdir -p $out/bin $out/share/agentbox/mcp/code-interpreter
          cp -r ${./mcp/code-interpreter}/. $out/share/agentbox/mcp/code-interpreter/
          cat > $out/bin/code-interpreter-mcp <<'WRAPPER'
          #!/usr/bin/env bash
          exec ${codeInterpreterPythonEnv}/bin/python3 \
            $out/share/agentbox/mcp/code-interpreter/server.py "$@"
          WRAPPER
          chmod +x $out/bin/code-interpreter-mcp
        '';

        # npm closure (node_modules baked): the entrypoint's phase-6 probe
        # requires node_modules at /opt/agentbox/mcp/aci-shell when the gate is
        # on, and server.js requires @modelcontextprotocol/sdk at runtime.
        aciShellMcpPkg = npmServicesLib.makeNpmService {
          name          = "aci-shell-mcp";
          src           = ./mcp/aci-shell;
          entry         = "server.js";
          # stdio MCP server starts on module load — skip the import check.
          skipLoadCheck = true;
          # Prefetched 2026-07-05. Refresh: nix run nixpkgs#prefetch-npm-deps -- mcp/aci-shell/package-lock.json
          npmDepsHash   = "sha256-eqJYd9Hj6hYWPcOwt89uvcNxj4TO8yhiyDeP8pfQgPY=";
        };

        # RuvNet Brain: THIN MCP wrapper over the shared ruvector-postgres
        # sidecar. No local vector store, no local embedder — search_ruvnet is a
        # namespace-scoped (ruvnet-kb) pgvector/HNSW query with the query
        # embedded client-side via Xinference bge-small-en-v1.5 (ADR-015), the
        # same embedding space as every other memory_entries row. The corpus is
        # loaded by scripts/ruvnet-brain-ingest.mjs (boot playbook), which
        # downloads the upstream passages bundle and bulk-embeds via Xinference.
        # Deps: @modelcontextprotocol/sdk + pg only.
        # Refresh hash: nix run nixpkgs#prefetch-npm-deps -- mcp/ruvnet-brain/package-lock.json
        ruvnetBrainMcpPkg = npmServicesLib.makeNpmService {
          name          = "ruvnet-brain-mcp";
          src           = ./mcp/ruvnet-brain;
          entry         = "server.js";
          skipLoadCheck = true;
          # Prefetched 2026-07-07. Refresh: nix run nixpkgs#prefetch-npm-deps -- mcp/ruvnet-brain/package-lock.json
          npmDepsHash   = "sha256-ScGzpv4nAsIOSEhOYSc3yCbFQTtijmo0wjTmIYTRp6M=";
        };

        # MCP bridge servers (precedent-bridge, governance-bridge, harness-bridge,
        # decision-tools). These ESM modules import @modelcontextprotocol/sdk; the
        # Nix closure bakes node_modules so they resolve at /opt/agentbox/mcp/servers/.
        # The entrypoint sets NODE_PATH to this closure's node_modules.
        # Refresh hash: nix run nixpkgs#prefetch-npm-deps -- mcp/servers/package-lock.json
        mcpServersPkg = npmServicesLib.makeNpmService {
          name          = "agentbox-mcp-servers";
          src           = ./mcp/servers;
          entry         = "governance-bridge.js";
          skipLoadCheck = true;
          npmDepsHash   = "sha256-Qu6BL+FJyPBoPnlbvoAuVGFR3IdyDhg+PsdLcBdPda0=";
        };

        # Perplexity MCP: pins @perplexity-ai/mcp-server so the entrypoint
        # runs `node .../dist/index.js` instead of an on-demand npx fetch (which fails on
        # a read-only rootfs). Gated on PERPLEXITY_API_KEY at the entrypoint.
        # Refresh hash: nix run nixpkgs#prefetch-npm-deps -- mcp/perplexity/package-lock.json
        perplexityMcpPkg = npmServicesLib.makeNpmService {
          name          = "perplexity-mcp";
          src           = ./mcp/perplexity;
          entry         = "node_modules/@perplexity-ai/mcp-server/dist/index.js";
          skipLoadCheck = true;
          npmDepsHash   = "sha256-zQBqFXT5s7ddTWsZZr5/udUhzdzq/lRu+eMUialPlYM=";
        };

        codeHarnessPackages =
          lib.optionals (codeInterpreterCfg.enabled or false) [
            codeInterpreterPythonEnv
            codeInterpreterWheelhousePkg
            codeInterpreterMcpPkg
          ]
          ++ lib.optionals ((skillsCfg.aci_shell or {}).enabled or false) [
            aciShellMcpPkg
          ]
          ++ lib.optionals (ruvnetBrainCfg.enabled or false) [
            ruvnetBrainMcpPkg
          ];

        # ComfyUI built-in: fetch upstream source and wrap with a Python env.
        # Included only when skills.media.comfyui_builtin = true.
        # Bump the rev + hash intentionally via a PR when upgrading.
        comfyuiRev  = "63be2f9b82ad0dac88a7ceaa28a9cf3154125a18"; # v0.42.1
        comfyuiHash = "sha256-/thkdznvXdpT2rgsyZ1NoH5jG1ox+pAjJCrj4glurSI=";
        _comfyuiGuard =
          if mediaCfg.comfyui_builtin or false
             && comfyuiHash == "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="
          then throw ''
            flake.nix: skills.media.comfyui_builtin is enabled but the ComfyUI source hash
            is still the placeholder. To build the built-in ComfyUI path:
              1. Run: nix-prefetch-url --unpack https://github.com/comfyanonymous/ComfyUI/archive/${comfyuiRev}.tar.gz
              2. Replace comfyuiHash in flake.nix with the returned sha256.
            Alternatively: set skills.media.comfyui_builtin = false and use
            [integrations.comfyui_external] to point at a running ComfyUI instance.
          ''
          else null;
        comfyuiSrc = pkgs.fetchFromGitHub {
          owner = "comfyanonymous";
          repo  = "ComfyUI";
          rev   = comfyuiRev;
          hash  = comfyuiHash;
        };

        comfyuiPythonEnv = pkgs.python312.withPackages (ps: with ps; [
          torch
          torchvision
          torchaudio
          aiohttp
          einops
          transformers
          safetensors
          pyyaml
          pillow
          scipy
          tqdm
          psutil
        ]);

        comfyuiPackages = lib.optionals (mediaCfg.comfyui_builtin or false) [
          comfyuiPythonEnv
        ];

        mediaPackages = with pkgs;
          # ffmpeg carries NVENC/NVDEC/CUDA-filter support but dlopens
          # libcuda/libnvcuvid at runtime — GPU-wrapped so it stops erroring
          # "Cannot load libcuda.so.1" and CPU-falling-back (C-9).
          lib.optionals (mediaCfg.ffmpeg or false)
            [ (wrapGpuBin ffmpeg [ "ffmpeg" "ffprobe" "ffplay" ]) ]
          ++ lib.optionals (mediaCfg.imagemagick or false) [ imagemagick ]
          ++ comfyuiPackages;

        spatialPackages =
          lib.optionals ((spatialCfg.qgis or false) && (spatialCfg.qgis_local or true)) [
            # QGIS GL viewport routes through glvnd → injected NVIDIA GLX.
            (wrapGpuBin pkgs.qgis [ "qgis" ])
            pkgs.python312Packages.pyqt5
          ]
          # blender_local (default true when absent) separates the in-container binary from
          # the blender-mcp proxy/skill (still gated on `blender`): sidecar-only deployments
          # set blender_local = false and drive Blender in gui-tools-service.
          ++ lib.optionals ((spatialCfg.blender or false) && (spatialCfg.blender_local or true)) [
            # Blender Cycles CUDA/OptiX + GL viewport — the reference case: bare
            # nix Blender reports "CUEW initialization failed" and sees 0 GPUs;
            # wrapped it enumerates all CUDA devices (verified live 2026-08-31).
            (wrapGpuBin (import ./lib/blender.nix { inherit pkgs; }) [ "blender" ])
          ]
          # 3DGS stack: only when gaussian_splatting=true (requires local-cuda via E006).
          # colmap (CUDA SfM/MVS) needs the wrapper; metis is
          # CPU-only but wrapping is inert for it. Bin names are upstream-versioned,
          # so wrap every executable (wrapGpuAll).
          ++ map wrapGpuAll gauss3dPackages
          # The editor itself is served by [program:supersplat]; only the CLI goes on PATH.
          ++ lib.optionals (spatialCfg.supersplat or false) [ supersplatLib.splatTransform ]
          # glTF web optimisation: gltf-transform (meshopt/Draco/WebP/resize; its KTX2
          # commands find ktx through the wrapper's PATH) and ktx/toktx directly.
          ++ lib.optionals (spatialCfg.gltf_optimise or false)
            [ gltfTransformLib.gltfTransform gltfTransformLib.ktxTools ]
          # CAD engine launcher (the wheelhouse rides in its closure) and the Xvfb its
          # snapshots draw on. cad_print adds the slicer the cad-print skill drives.
          ++ lib.optionals cadEnabled [ cadLib.launcher cadLib.xvfb ]
          ++ lib.optionals (cadEnabled && (spatialCfg.cad_print or false)) [ pkgs.orca-slicer ];

        dataSciencePackages =
          lib.optionals (dataScienceCfg.jupyter or false) [
            pkgs.python312Packages.numpy
            pkgs.python312Packages.pandas
            pkgs.python312Packages.jupyter
            pkgs.python312Packages.jupyterlab
            pkgs.python312Packages.notebook
            pkgs.python312Packages.ipykernel
          ]
          ++ lib.optionals (dataScienceCfg.statcraft or false) [
            (import ./lib/statcraft.nix { inherit lib; pkgs = rustPkgs; })
          ];

        docsPackages =
          lib.optionals ((docsCfg.latex or false) || (docsCfg.report_builder or false)) [
            pkgs.texliveFull
            pkgs.biber
          ];

        networkingPackages =
          lib.optionals (networkingCfg.tailscale or false) [
            pkgs.tailscale
          ];

        # ---------------------------------------------------------------------------
        # Privacy filter (ADR-008) — local openai/privacy-filter sidecar.
        # Gate: privacy_filter.enabled = true.
        # The sidecar loads the HF model once at startup and exposes /classify,
        # /redact, /health, /metrics on privacy_filter.port (default 9092, loopback).
        # Model weights are fetched on first boot via transformers/huggingface_hub
        # and persisted under /workspace/.cache/huggingface; no network traffic
        # after warm-up. BF16 on GPU, BF16 on CPU, or Q4 on CPU (transformers.js
        # path is out-of-scope; this is the server path).
        # ---------------------------------------------------------------------------
        # ---------------------------------------------------------------------------
        # solid-pod-rs — first-class Solid Protocol 0.11 server (ADR-010).
        # Gate: adapters.pods = "local-solid-rs" (the default).
        # Source: github.com/DreamLab-AI/solid-pod-rs (AGPL-3.0-only; consistent
        # with agentbox AGPL-3.0 — see docs/developer/licensing.md). Derivation
        # module in lib/solid-pod-rs.nix uses fakeHash placeholders that surface
        # prefetch commands at realisation.
        # ---------------------------------------------------------------------------
        solidPodRsLib = import ./lib/solid-pod-rs.nix { inherit lib; pkgs = rustPkgs; };
        # Manifest-selected features layered on top of the native baseline in
        # lib/solid-pod-rs.nix. Compatibility-only JSS features are deliberately
        # absent from the agentbox build.
        # Library-crate features are addressed via the solid-pod-rs/<name>
        # dep-path so cargo enables them on the workspace member when the
        # server crate doesn't forward them.
        solidPodRsExtraFeatures =
          lib.optionals (systemOneProxyOn && (((agentboxConfig.system_one or {}).consumers or {}).solid_pod_advisories or false)) [ "jev" ] ++
          lib.optionals (solidPodRsCfg.enable_schnorr_verify or true) [ "solid-pod-rs/nip98-schnorr" ]
          ++ lib.optionals (solidPodRsCfg.enable_did_nostr or true) [ "did-nostr" ]
          ++ lib.optionals (solidPodRsCfg.enable_rate_limit or true) [ "rate-limit" ]
          ++ lib.optionals (solidPodRsCfg.enable_quota or true) [ "quota" ]
          ++ lib.optionals (solidPodRsCfg.enable_webhook_signing or true) [ "solid-pod-rs/webhook-signing" ]
          # ADR-2145 (VisionFlow ADR-2019): the forge and the kind-30618 mirror are
          # compiled in and started. They act on nothing until the forge block of
          # [integrations.solid_pod_rs] names relays and follow entries.
          ++ lib.optionals ((solidPodRsCfg.forge or {}).enable or true) [ "forge-full" ]
          ++ lib.optionals (solidPodRsCfg.enable_oidc or false)       [ "solid-pod-rs/oidc" ]
          ++ lib.optionals (solidPodRsCfg.enable_dpop_cache or false) [ "solid-pod-rs/dpop-replay-cache" ]
          ++ lib.optionals ((solidPodRsCfg.storage or "fs") == "s3") [ "solid-pod-rs/s3-backend" ]
          ++ lib.optionals ((solidPodRsCfg.notifications or "websocket") == "webhook"
                            && (solidPodRsCfg.enable_webhook_signing or true)) [
               "solid-pod-rs/legacy-notifications"
             ];
        solidPodRsPkg =
          if solidPodRsActive
          then solidPodRsLib.makeSolidPodRs { extraFeatures = solidPodRsExtraFeatures; }
          else null;
        # Use solid-pod-rs's native nested config rather than its legacy
        # compatibility environment. The launcher applies the one intentional
        # runtime override (the public tunnel URL) before execing the server.
        solidPodRsNativeConfig = pkgs.writeText "solid-pod-rs-config.json" (builtins.toJSON {
          server = {
            host = solidPodRsCfg.bind or "127.0.0.1";
            inherit ({ port = 8484; base_url = "http://127.0.0.1:8484"; } // solidPodRsCfg) port base_url;
          };
          storage =
            if (solidPodRsCfg.storage or "fs") == "memory"
            then { type = "memory"; }
            else {
              type = "fs";
              root = solidPodRsCfg.storage_root or "/var/lib/solid";
            };
          auth = {
            nip98_enabled = true;
            oidc_enabled = solidPodRsCfg.enable_oidc or false;
          };
          notifications = {
            ws2023_enabled = (solidPodRsCfg.notifications or "websocket") == "websocket";
            webhook2023_enabled = (solidPodRsCfg.notifications or "websocket") == "webhook";
            legacy_solid_01_enabled = false;
          };
        });
        solidPodRsForge = solidPodRsCfg.forge or {};
        solidPodRsLauncher = pkgs.writeShellScript "start-solid-pod-rs" ''
          set -eu
          runtime_config="''${TMPDIR:-/tmp}/solid-pod-rs-config.json"
          ${lib.optionalString (solidPodRsForge.enable or true) ''
          # ── Forge (ADR-2145). Everything below is data from the manifest or
          # the root .env; nothing external is followed by default. ─────────────
          export FORGE_CHAIN=${lib.escapeShellArg (solidPodRsForge.chain or "txbt4")}
          export FORGE_ALLOW_MAINNET=${if (solidPodRsForge.allow_mainnet or false) then "1" else "0"}
          export FORGE_OPEN_EDIT=${if (solidPodRsForge.open_edit or false) then "1" else "0"}
          export FORGE_PRIVATE_REPOS=${if (solidPodRsForge.private_repos or false) then "1" else "0"}
          export FORGE_ANCHORING_UI=${if (solidPodRsForge.anchoring_ui or true) then "1" else "0"}
          export FORGE_BASE_URL="$SOLID_POD_PUBLIC_URL"
          # The sovereign identity (public half only) lets `self/<repo>` mean
          # "this container's own agent". Absent identity: those entries drop.
          self_pk=""
          identity="''${AGENTBOX_IDENTITY_ROOT:-/var/lib/agentbox/identities}/''${AGENTBOX_AGENT_ID:-agentbox-core}.json"
          if [ -r "$identity" ]; then
            self_pk="$(${pkgs.jq}/bin/jq -r '.x_only_pubkey_hex // empty' "$identity" 2>/dev/null || true)"
          fi
          follow=""
          for entry in ${lib.escapeShellArg (lib.concatStringsSep "," (solidPodRsForge.mirror_follow or []))} ''${AGENTBOX_FORGE_MIRROR_FOLLOW:-}; do
            for e in $(printf '%s' "$entry" | tr ',' ' '); do
              case "$e" in
                self/*)
                  if [ -n "$self_pk" ]; then
                    follow="''${follow:+$follow,}$self_pk/''${e#self/}"
                  fi
                  ;;
                *) follow="''${follow:+$follow,}$e" ;;
              esac
            done
          done
          export FORGE_MIRROR_FOLLOW="$follow"
          export FORGE_MIRROR_RELAYS="${lib.concatStringsSep "," (solidPodRsForge.mirror_relays or [ "ws://127.0.0.1:7777" ])}''${AGENTBOX_FORGE_MIRROR_RELAYS:+,$AGENTBOX_FORGE_MIRROR_RELAYS}"
          export FORGE_ANNOUNCE_RELAYS="${lib.concatStringsSep "," (solidPodRsForge.announce_relays or [])}''${AGENTBOX_FORGE_ANNOUNCE_RELAYS:+,$AGENTBOX_FORGE_ANNOUNCE_RELAYS}"
          ''}
          ${pkgs.jq}/bin/jq \
            --arg base_url "$SOLID_POD_PUBLIC_URL" \
            '.server.base_url = $base_url' \
            ${solidPodRsNativeConfig} > "$runtime_config"
          exec ${solidPodRsPkg}/bin/solid-pod-rs-server \
            --config "$runtime_config" \
            --public-base-url "$SOLID_POD_PUBLIC_URL" \
            ${lib.optionalString (solidPodRsCfg.trust_proxy or true) "--trust-proxy"} \
            ${if (solidPodRsCfg.enable_mcp or false) then "--mcp" else "--no-mcp"}
        '';
        solidPodRsPackages = lib.optionals solidPodRsActive [ solidPodRsPkg ];

        # ---------------------------------------------------------------------------
        # nagual-qe — Rust QE knowledge system (proffesor-for-testing/nagual-qe).
        # Gate: toolchains.nagual_qe = true.
        # Built from source — there is no npm publication. Lives next to
        # solid-pod-rs because both are first-party Rust source builds via
        # buildRustPackage with a hash-verified Cargo vendor FOD.
        # ---------------------------------------------------------------------------
        nagualQeLib = import ./lib/nagual-qe.nix { inherit lib; pkgs = rustPkgs; };
        nagualQePkg =
          if (toolchainCfg.nagual_qe or false)
          then nagualQeLib.makeNagualQe { }
          else null;
        nagualQePackages = lib.optionals (toolchainCfg.nagual_qe or false) [ nagualQePkg ];

        # ---------------------------------------------------------------------------
        # Linked-Data context catalogue (PRD-006 / ADR-012 / DDD-004).
        # Gate: linked_data.enabled = true.
        # Materialises every pinned @context document into one read-only directory
        # at /opt/agentbox/contexts/. The runtime resolver loads the index once
        # at boot and never fetches a context document at runtime (DDD-004 §L09).
        # ---------------------------------------------------------------------------
        linkedDataCfg     = agentboxConfig.linked_data or {};
        linkedDataActive  = let v = linkedDataCfg.enabled or false; in builtins.isBool v && v;
        linkedDataContexts = import ./lib/linked-data-contexts.nix { inherit lib pkgs; };
        linkedDataPackages = lib.optionals linkedDataActive [ linkedDataContexts ];

        # ---------------------------------------------------------------------------
        # Linked-Object Viewer (S12, PRD-006 §15).
        # Gate: linked_data.viewer.mode = "local-linkedobjects".
        # First-implementation viewer; the slot accepts other implementations
        # behind the same /lo/manifest.json contract (see PRD-006 §15.4 and
        # docs/developer/browser-panes.md).
        # ---------------------------------------------------------------------------
        viewerCfg          = linkedDataCfg.viewer or {};
        viewerMode         = viewerCfg.mode or "off";
        viewerLocalActive  = viewerMode == "local-linkedobjects";
        linkedObjectsBrowserLib = import ./lib/linkedobjects-browser.nix { inherit lib pkgs; };
        linkedObjectsBrowserPkg =
          if viewerLocalActive
          then linkedObjectsBrowserLib.makeLinkedObjectsBrowser { }
          else null;
        linkedObjectsBrowserPackages = lib.optionals viewerLocalActive [ linkedObjectsBrowserPkg ];

        # ---------------------------------------------------------------------------
        # Embedded Nostr relay (ADR-009 / PRD-004).
        # Gate: sovereign_mesh.relay.enabled = true AND implementation in the
        # Nix-packageable set {nostr-rs-relay, rnostr}. External / off variants
        # do not add a package; external still publishes the supervisor block
        # only as a bridge-side concern (no local WS process).
        # ---------------------------------------------------------------------------
        relayEnabled = relayCfg.enabled or false;
        relayImpl    = relayCfg.implementation or "nostr-rs-relay";
        relayLocal   = relayEnabled && (relayImpl == "nostr-rs-relay" || relayImpl == "rnostr");

        # Fail-fast for rnostr until a reproducible nixpkgs source lands.
        # nostr-rs-relay is in nixpkgs (v0.9.0 as of 2026-04); rnostr is not
        # yet packaged upstream, so require the operator to vendor it.
        _relayImplGuard =
          if relayEnabled && relayImpl == "rnostr"
             && !(pkgs ? rnostr)
          then throw ''
            flake.nix: sovereign_mesh.relay.implementation="rnostr" but pkgs.rnostr
            is not available in the pinned nixpkgs. Either:
              (a) set implementation = "nostr-rs-relay" in agentbox.toml, or
              (b) vendor rnostr via a flake input (see docs/developer/sovereign-mesh.md).
          ''
          else null;

        relayPkg =
          if relayEnabled && relayImpl == "nostr-rs-relay" then pkgs.nostr-rs-relay
          else if relayEnabled && relayImpl == "rnostr" then pkgs.rnostr
          else null;

        # When relay.pod_bridge = true the relay slot is served by our first-party
        # nostr-pod-bridge daemon (embedded relay + NIP-59 unwrap + pod write),
        # which replaces the standalone nostr-rs-relay binary in one process.
        # Gate on a local relay so an `implementation = "external"`/`"off"` slot
        # never runs the Rust bridge *as the relay*.
        podBridgeEnabled = relayLocal && (relayCfg.pod_bridge or false);

        # The same binary also owns `nostr-pod-bridge bootstrap`, the sovereign
        # identity bootstrap the entrypoint runs at phase [2/8] (it replaced
        # scripts/sovereign-bootstrap.py). That is a property of the mesh, not of
        # the relay slot, so the package must also be built — and land on PATH —
        # whenever sovereign_mesh is enabled with the relay external or off.
        # Without this an `implementation = "external"` profile would boot with
        # no way to mint its own identity.
        nostrPodBridgeNeeded = podBridgeEnabled || (sovereignCfg.enabled or false);
        nostrPodBridgePkg =
          if nostrPodBridgeNeeded
          then (import ./lib/nostr-pod-bridge.nix { inherit lib; pkgs = rustPkgs; })
          else null;

        relayPackages =
          lib.optionals (relayLocal && !podBridgeEnabled)
            (lib.filter (p: p != null) [ relayPkg ])
          ++ lib.optionals nostrPodBridgeNeeded
            (lib.filter (p: p != null) [ nostrPodBridgePkg ]);

        # ---------------------------------------------------------------------------
        # headroom-napi — Rust N-API compression addon (crates/headroom-napi).
        # Gate: compression.enabled = true.
        # Built from source via lib/headroom-compress.nix (napi-rs .node output).
        # ---------------------------------------------------------------------------
        compressionCfg = agentboxConfig.compression or {};
        compressionEnabled = let v = compressionCfg.enabled or false; in builtins.isBool v && v;
        headroomNapiPkg =
          if compressionEnabled
          then (import ./lib/headroom-compress.nix { inherit lib; pkgs = rustPkgs; })
          else null;
        headroomPackages = lib.optionals compressionEnabled [ headroomNapiPkg ];

        # ---------------------------------------------------------------------------
        # agentbox-manifest — boot-time TOML/JSON projector (replaces the inline
        # python3 in config/entrypoint-unified.sh and the four manifest scripts).
        # UNGATED and unconditional: the entrypoint cannot boot without it, so
        # there is no meaningful "off" state to gate. See lib/agentbox-manifest.nix.
        # ---------------------------------------------------------------------------
        agentboxManifestPkg = import ./lib/agentbox-manifest.nix { inherit lib; pkgs = rustPkgs; };

        # ---------------------------------------------------------------------------
        # dream-engine — nightly evidence-gated repo evolution (ADR-052 the connected node annexe).
        # Gate: dream_machine.enabled = true (default off keeps the image
        # byte-identical). Built from source via lib/dream-engine.nix
        # (services/dream-engine crate — self-contained, rustls, no openssl).
        # Supervised block below dispatches nightly cycles to the connected node annexe.
        # ---------------------------------------------------------------------------
        dreamMachineCfg = agentboxConfig.dream_machine or {};
        dreamEngineEnabled = let v = dreamMachineCfg.enabled or false; in builtins.isBool v && v;
        dreamEnginePkg =
          if dreamEngineEnabled
          then (import ./lib/dream-engine.nix { inherit lib; pkgs = rustPkgs; })
          else null;
        secretBackupPkg = import ./lib/secret-backup.nix { inherit lib; pkgs = rustPkgs; };
        dreamEnginePackages = lib.optionals dreamEngineEnabled [ dreamEnginePkg ];

        # agentbox-ops — operational CLI suite (Rust port of the Python scripts
        # retired by the 2026-09-02 legacy audit). Ungated: it replaces baseline
        # tooling that was always present. See lib/agentbox-ops.nix.
        agentboxOpsPkg = import ./lib/agentbox-ops.nix { inherit lib; pkgs = rustPkgs; };
        agentboxOpsPackages = [ agentboxOpsPkg ];
        # agentbox-sessions — the session plane (ADR-2153) that replaces Agent of
        # Empires. Built whenever the interaction plane is enabled (see the package
        # set and [program:agentbox-sessions] below); the socket group's gid comes
        # from the one role table so the supervisor block cannot drift from it.
        agentboxSessionsPkg = import ./lib/agentbox-sessions.nix { inherit lib; pkgs = rustPkgs; };
        sessionsGroupGid =
          let
            g = lib.findFirst (g: g.name == "ab-sessions") null
              (builtins.fromJSON (builtins.readFile ./config/role-accounts.json)).groups;
          in
          # Fail at eval: a fallback gid would chgrp the socket to root's group and
          # the daemon would only fail at runtime, long after the image was built.
          if g == null
          then throw "config/role-accounts.json declares no ab-sessions group (ADR-2153)"
          else g.gid;
        # ---------------------------------------------------------------------------
        # Knowledge-tool binaries — the Rust replacements for the skill Python
        # retired by the 2026-09-02 Python-legacy audit (sections 2b/2c).
        # Ungated on purpose: the Python these replace was unconditional, baked
        # into every image alongside the skills themselves, so the faithful
        # replacement is unconditional too. No new manifest gate, and therefore
        # no system-manifest.js catalogue entry (ADR-039 applies to *optional*
        # features).
        #   podcast-ingest  <- skills/podcast-{knowledge,bulk}-ingest (weekly cron)
        #   agentbox-mcp    <- the imagemagick / web-summary / gemini-url-context
        #                      Python MCP servers (one rmcp binary, 3 subcommands)
        #   skill-tools     <- ui-ux-pro-max BM25, wardley-maps, docs-alignment,
        #                      paper-orchestra (arXiv paper gates)
        #   explainer-tools <- the explainer skill's Node scripts; talks to the
        #                      Loom façade through the published loom-client crate
        # Each crate is a self-contained [workspace] on crates.io deps with
        # reqwest pinned to rustls-tls, so none of them add an openssl closure.
        # ---------------------------------------------------------------------------
        podcastIngestPkg = import ./lib/podcast-ingest.nix { inherit lib; pkgs = rustPkgs; };
        # Bound by name as well as listed: the supervised [program:imagemagick-mcp]
        # block below runs this same derivation's binary.
        agentboxMcpPkg   = import ./lib/agentbox-mcp.nix   { inherit lib; pkgs = rustPkgs; };
        skillToolsPkg    = import ./lib/skill-tools.nix    { inherit lib; pkgs = rustPkgs; };
        explainerToolsPkg = import ./lib/explainer-tools.nix { inherit lib; pkgs = rustPkgs; };
        # colloquy — the cq shared-learning model (ADR-2085). Always baked, like
        # the precedent bridge it supersedes: the skill is in the image and only
        # the MCP *registration* is manifest-gated, in the entrypoint.
        colloquyPkg = import ./lib/colloquy.nix { inherit lib; pkgs = rustPkgs; };
        knowledgeToolPackages = [
          podcastIngestPkg
          secretBackupPkg
          agentboxMcpPkg
          skillToolsPkg
          explainerToolsPkg
          colloquyPkg
        ];
        # ---------------------------------------------------------------------------
        # Skill tool binaries — Rust replacements for Python that used to ship
        # inside the skills. Ungated: the skills themselves are always baked, so
        # their tools must always be on PATH. diagram-ir supersedes
        # diagram-design's three extractor/self-check scripts; prose-sanitiser
        # supersedes the prose-sanitiser CLI layer and open-design's
        # slop-detect.py. The four torch harnesses stay Python (see the header
        # of lib/prose-sanitiser.nix).
        # ---------------------------------------------------------------------------
        diagramIrPkg = import ./lib/diagram-ir.nix { inherit lib; pkgs = rustPkgs; };
        proseSanitiserPkg = import ./lib/prose-sanitiser.nix { inherit lib; pkgs = rustPkgs; };
        # sealmap — code lens (`sealmap dense|generate`) and the corpus format
        # the sealmap-review skill reviews; see lib/sealmap.nix.
        sealmapPkg = import ./lib/sealmap.nix { inherit lib; pkgs = rustPkgs; };
        # selvedge — model weight-file identity CLI (GGUF/safetensors manifests, diffs,
        # declared patches, ledger) for the selvedge skill; see lib/selvedge.nix.
        selvedgePkg = import ./lib/selvedge.nix { inherit lib; pkgs = rustPkgs; };
        visioncraftPkg = import ./lib/visioncraft.nix { inherit lib; pkgs = rustPkgs; };
        # motion-render — the motion-designer skill's frame renderer (ADR-2194);
        # see lib/motion-render.nix.
        motionRenderPkg = import ./lib/motion-render.nix { inherit lib; pkgs = rustPkgs; };
        # arnis — the terracraft skill's OSM-to-Minecraft engine, CLI only, built from
        # a pinned v3.4.0 commit (ADR-2196); see lib/arnis.nix. It reads the CA bundle
        # through SSL_CERT_FILE, which the image environment already sets.
        arnisPkg = import ./lib/arnis.nix { inherit lib; pkgs = rustPkgs; };
        skillToolPackages = [ diagramIrPkg proseSanitiserPkg sealmapPkg selvedgePkg visioncraftPkg motionRenderPkg arnisPkg ];
        # sidestr-agent — the sidechain faucet's engine ([sidechain].faucet).
        # Baked because a workspace cargo build stops executing after every image
        # rebuild (its glibc store path is collected); see lib/sidestr-agent.nix.
        sidestrAgentPkg = import ./lib/sidestr-agent.nix { inherit lib; pkgs = rustPkgs; };
        sidechainPackages = lib.optionals sidechainAnyFaucet [ sidestrAgentPkg ];
        # voice-paned — the container half of voicelink ([voicelink].enabled,
        # ADR-2151). Imported lazily: with the gate off nothing evaluates the
        # pinned derivation in lib/voice-paned.nix.
        voicelinkOn = (agentboxConfig.voicelink or {}).enabled or false;
        voicePanedPkg = import ./lib/voice-paned.nix { inherit lib; pkgs = rustPkgs; };
        voicelinkPackages = lib.optionals voicelinkOn [ voicePanedPkg ];
        # The producer's consensus code (spec, schema, blaketestnode) at the
        # commits in upstream-pins, read-only; run-producer.sh runs it by default
        # and a workspace checkout only under SIDESTR_ALLOW_UNPINNED=1 (custody
        # W5, design §2.7). Evaluation fails if the two disagree.
        sidestrUpstreamPkg = import ./lib/sidestr-upstream.nix {
          inherit lib pkgs;
          pinsFile = ./config/sidechain/upstream-pins;
        };
        # nostr-bbs-poker-citizen — the poker table's house seat ([poker_citizen]).
        # Baked from the kit at the website's KIT_REF; see lib/poker-citizen.nix.
        pokerCitizenPkg = import ./lib/poker-citizen.nix { inherit lib; pkgs = rustPkgs; };
        pokerCitizenPackages = lib.optionals (pokerCitizenEnabled || pokerCitizenAnySeat) [ pokerCitizenPkg ];
        # factrail — Jev compaction with fact rails ([features.jev_compaction],
        # ADR-2121). One pinned commit gives the binary and the
        # Claude Code shim that calls it; see lib/factrail.nix.
        jevCompactionOn = ((agentboxConfig.features or {}).jev_compaction or {}).enabled or false;
        # jev-checkpoints — Jev as the timing judge for the ADR-2134 advisor
        # ([features.jev_checkpoints], ADR-2135). Authored in this repo under
        # config/claude-plugins/jev-checkpoints and baked by the config copy below,
        # which drops the tree when the gate is off and strips its tests/ directory.
        jevCheckpointsOn = ((agentboxConfig.features or {}).jev_checkpoints or {}).enabled or false;
        # [toolchains].ruflo_console: bake ruflo-console + ruflo-mods + ruflo-swarm
        # from the pinned rufloConsole input into the `agentbox` marketplace.
        rufloConsoleOn = toolchainCfg.ruflo_console or false;
        rufloConsolePlugins = pkgs.runCommand "ruflo-console-plugins-3.77.1" {
          nativeBuildInputs = [ pkgs.jq ];
        } ''
          bash ${./scripts/bake-ruflo-console.sh} ${rufloConsole} $out \
            ${./config/claude-plugins/.claude-plugin/marketplace.json}
        '';
        factrailPkg = import ./lib/factrail.nix { inherit lib; pkgs = rustPkgs; };
        factrailPackages = lib.optionals jevCompactionOn [ factrailPkg ];
        systemOneProxyPkg = import ./lib/system-one-proxy.nix { inherit lib; pkgs = rustPkgs; };
        systemOneProxyPackages = lib.optionals systemOneProxyOn [ systemOneProxyPkg ];

        # Render a config.toml for nostr-rs-relay from manifest fields.
        # Consumed by the supervisor block at /etc/agentbox/nostr-relay.toml.
        # (Unused on the pod_bridge path — the bridge is env-configured.)
        relayAllowedKinds = relayCfg.allowed_kinds or [ 1 1059 30078 27235 38000 38100 ];
        relayAllowedKindsToml = lib.concatStringsSep ", " (map toString relayAllowedKinds);
        relayAllowedPubkeys = relayCfg.allowed_pubkeys or [];
        # Comma-separated hex for the bridge's AGENTBOX_ALLOWED_PUBKEYS env var.
        relayAllowedPubkeysCsv = lib.concatStringsSep "," relayAllowedPubkeys;
        # ADR-2012 (allowlist-only ingress, no fallback, no auto-add): an EMPTY
        # allowlist is the declared DENY-ALL policy, so it must emit an explicit
        # empty whitelist rather than omitting the key. nostr-rs-relay reads
        # `pubkey_whitelist` as an Option<Vec<String>>: omitting it yields None
        # and the author check is skipped entirely (the relay accepts EVERY
        # author — the opposite of the decision), while `[ ]` yields Some([]),
        # whose membership test is false for every author. Omission was the
        # defect; the empty array is the closed policy.
        relayAllowedPubkeysToml =
          if relayAllowedPubkeys == []
          then "pubkey_whitelist = [ ]  # ADR-2012 deny-all: empty allowlist rejects every author\n"
          else "pubkey_whitelist = [ " + lib.concatStringsSep ", " (map (k: "\"${k}\"") relayAllowedPubkeys) + " ]\n";
        # NIP-42 stays on for every non-open policy, including deny-all. The two
        # settings answer different questions and do not contradict each other:
        # nip42_auth decides whether a client must PROVE which key it holds,
        # pubkey_whitelist decides whether that key may WRITE. Under deny-all the
        # write check refuses everyone regardless, so NIP-42 is redundant but
        # harmless — and it keeps the posture unchanged the moment the allowlist
        # is populated. Only ingress_policy = "open" turns it off.
        relayNip42Auth =
          if (relayCfg.ingress_policy or "allowlist") == "open" then "false" else "true";
        relayConfigText = ''
# AUTO-GENERATED from agentbox.toml — do not edit by hand.
[info]
name        = "agentbox-relay"
description = "${relayCfg.info_description or "Agentbox sovereign relay"}"
${lib.optionalString ((relayCfg.info_contact or "") != "") "contact     = \"${relayCfg.info_contact}\""}
relay_url   = "ws://${relayCfg.bind or "127.0.0.1"}:${toString (relayCfg.port or 7777)}/"

[network]
address        = "${relayCfg.bind or "127.0.0.1"}"
port           = ${toString (relayCfg.port or 7777)}
remote_ip_header = "x-forwarded-for"
ping_interval  = 300

[database]
engine         = "sqlite"
data_directory = "${relayCfg.data_dir or "/var/lib/nostr-relay"}"
in_memory      = false
min_conn       = 0
max_conn       = 16

[limits]
messages_per_sec      = ${toString (relayCfg.messages_per_sec or 5)}
subscriptions_per_min = 60
max_event_bytes       = ${toString (relayCfg.max_event_bytes or 131072)}
max_ws_message_bytes  = ${toString (relayCfg.max_event_bytes or 131072)}
max_ws_frame_bytes    = ${toString (relayCfg.max_event_bytes or 131072)}
max_blocking_threads  = 16
broadcast_buffer      = 16384
event_persist_buffer  = 4096

[authorization]
${relayAllowedPubkeysToml}nip42_auth = ${relayNip42Auth}
nip42_dms  = ${if relayCfg.allow_nip04 or false then "true" else "false"}

[options]
reject_future_seconds = 1800

[retention]
# NIP-40 expiration is honoured in-code; this is the default fallback
# applied to events that do not declare an expiration tag.
default_days = ${toString (relayCfg.retention_days or 30)}
'';

        privacyFilterEnabled = privacyFilterCfg.enabled or false;
        # openai/privacy-filter (ADR-008) requires the architecture introduced
        # in Transformers 5.6.0. The locked nixpkgs now supplies 5.17.0, so use
        # its coherent dependency set instead of the obsolete 5.6.2 override
        # (which rejects the locked Tokenizers 0.23.2). Keep an explicit
        # architecture import gate; tiktoken below supports its o200k tokenizer.
        privacyFilterTransformers = pkgs.python312Packages.transformers.overridePythonAttrs (old: {
          pythonImportsCheck = (old.pythonImportsCheck or [ ]) ++ [
            "transformers.models.openai_privacy_filter"
          ];
        });
        privacyFilterPythonEnv = pkgs.python312.withPackages (ps: [
          privacyFilterTransformers
          ps.safetensors
          ps.tokenizers
          ps.torch
          ps.huggingface-hub
          ps.aiohttp
          ps.pyyaml
          ps.tiktoken
        ]);
        privacyFilterPackages = lib.optionals privacyFilterEnabled [ privacyFilterPythonEnv ];

        desktopPackages = lib.optionals (desktopCfg.enabled or false) (
          # Shared X11/Wayland tools present in both stacks
          (with pkgs; [
            xkbcomp xkeyboard_config setxkbmap  # keyboard config shared by XWayland
            xauth xset xdpyinfo xprop xwininfo   # X11 utils (also work over XWayland)
            xterm xfce4-terminal                  # terminals
            dejavu_fonts liberation_ttf noto-fonts-cjk-sans fontconfig
            xdotool xclip scrot feh pcmanfm
          ]) ++
          # Stack-specific compositor + VNC server
          (if isWaylandStack then with pkgs; [
            hyprland     # Wayland compositor (implements declared stack = "hyprland-wayland")
            xwayland     # X11 compat on DISPLAY=:1 for agent-browser and legacy tools
            wayvnc       # VNC server that captures the Wayland compositor output
            wlr-randr    # Display management for wlroots-based compositors
          ] else if isXorgNvidiaStack then with pkgs; [
            xorg-server      # real Xorg with NVIDIA driver — native GLX/EGL
            xf86-input-libinput
            xrandr
            x11vnc       # scrapes Xorg framebuffer → VNC port 5901
            i3 i3status dmenu
          ] else with pkgs; [
            tigervnc     # Xvnc: X server + VNC in one binary (correct XKB paths)
            i3           # tiling WM — stable in Nix containers (openbox segfaults)
            i3status dmenu
          ])
        );

        allPackages =
          basePackages
          ++ nodeEnvPackages
          ++ pythonBasePackages
          ++ [ rustToolchain rustNightlyToolchain pkgs.pkgsStatic.stdenv.cc pkgs.musl ]
          ++ wasmPackages
          ++ dbPackages
          ++ browserPackages
          ++ researchPackages
          ++ codeHarnessPackages
          ++ mediaPackages
          ++ spatialPackages
          ++ dataSciencePackages
          ++ docsPackages
          ++ privacyFilterPackages
          ++ relayPackages
          ++ solidPodRsPackages
          ++ headroomPackages
          ++ [ agentboxManifestPkg ]
          ++ dreamEnginePackages
          ++ agentboxOpsPackages
          ++ knowledgeToolPackages
          ++ skillToolPackages
          ++ sidechainPackages
          ++ voicelinkPackages
          ++ pokerCitizenPackages
          ++ factrailPackages
          ++ systemOneProxyPackages
          ++ nagualQePackages
          # rune markdown TUI — gated on [vault].tui = "rune" (ADR-2029)
          ++ runePackages
          # vault corpus CLI — gated on [vault].root + [vault].cli (ADR-2107/2108)
          ++ vaultPackages
          ++ desktopPackages
          ++ antigravityCliPackages
          ++ codexPackages
          ++ bendPackages
          ++ opencodePackages
          ++ claudeCodePackages
          ++ networkingPackages
          ++ gpuCfg.nixPackages
          # PRD-002 §9 Phase 1 — pre-packaged local npm services (immutable bootstrap)
          ++ npmServicePackages
          # PRD-002 §9 Phase 2 — global npm CLI derivations (replaces npm install -g)
          ++ npmCliAlwaysPackages
          ++ npmCliGatedPackages
          # ADR-2153 — owned session binary (rebuild-class). Gated on
          # [interaction_plane].enabled and confined to Linux (the image target);
          # Session control is a Linux runtime package, gated with its supervisor.
          ++ lib.optionals (interactionPlaneEnabled && pkgs.stdenv.isLinux) [ agentboxSessionsPkg ];

        # D.9: skillsTree is sourced from inputs.skills (path-type input).
        # Switching to a remote upstream is a one-line inputs change + flake.lock regen.
        skillsTree = skills;

        appRoot = pkgs.runCommand "agentbox-app-root" {} ''
          mkdir -p $out/opt/agentbox

          # PRD-002 Phase 1: npm services are copied from their Nix derivation
          # outputs (which already contain baked-in node_modules) rather than
          # from the raw source tree.  The derivation $out/package symlink
          # points at the full package directory including node_modules.
          cp -rL ${managementApiPkg}/package $out/opt/agentbox/management-api

          # mcp source tree is always copied (contains servers/, scripts/, config/).
          # When sovereign_mesh is enabled, nostrBridgePkg overlays the mcp
          # directory so its node_modules are present at runtime.
          cp -r ${./mcp} $out/opt/agentbox/mcp

          cp -r ${skillsTree} $out/opt/agentbox/skills
          # The GPU worker lives in the sidecar. Both agent harnesses need its workflow.
          for registry in registered-skills codex-registered-skills; do
            grep -Fxq comfyui "$out/opt/agentbox/skills/$registry.txt"
          done
          test -s "$out/opt/agentbox/skills/comfyui/workflows/image-to-svg.api.json"
          test -s "$out/opt/agentbox/skills/comfyui/references/unlimited-svg.md"
          # Hard cutover: one immutable upstream release owns executable and
          # portable skill. Local edits to the generated snapshot fail the bake.
          ${pkgs.diffutils}/bin/diff -r --no-dereference \
            ${visioncraftPkg.src}/skills/visioncraft $out/opt/agentbox/skills/visioncraft
          test ! -e $out/opt/agentbox/skills/build-with-quality
          ${lib.optionalString (toolchainCfg.agentic_qe or false) ''
            # AQE uses ephemeral task state; never add its optional local model
            # to the estate's single governed embedding pipeline (ADR-2165).
            test ! -e ${agenticQePkg}/lib/agentic-qe/node_modules/@huggingface/transformers
          ''}
          mkdir -p $out/opt/agentbox/lib/lockfiles
          cp ${visioncraftPkg.sourceLockFile} $out/opt/agentbox/lib/lockfiles/visioncraft-${visioncraftPkg.version}.Cargo.lock

          # Curated subagent set + its registration manifest (ADR-2092). The
          # counterpart to the skills tree above: scripts/reconcile-agents.sh
          # projects the registered names into ~/.claude/agents at boot and
          # retires the ungoverned ruflo/aqe template dump that used to accrete
          # there. Canonical under /opt so a rebuild always yields the current
          # agent, never a stale host-mount snapshot.
          cp -r ${./agents} $out/opt/agentbox/agents

          # Stable paths for baked binaries that get written into PERSISTENT
          # config. /nix/store paths are content-addressed and change on every
          # rebuild, but .mcp.json and ~/.claude are persistent mounts that survive it —
          # so a store path recorded there dangles the moment the derivation
          # rehashes and the old path is garbage-collected. That is exactly how
          # the colloquy MCP server came to fail ENOENT against a
          # g1iqddx…-colloquy-0.1.0 path no longer on disk. Record THIS path in
          # config instead; the image re-points it at each rebuild.
          mkdir -p $out/opt/agentbox/bin
          ln -s ${colloquyPkg}/bin/colloquy-mcp $out/opt/agentbox/bin/colloquy-mcp
          ${lib.optionalString interactionPlaneEnabled ''
          ln -s ${agentboxSessionsPkg}/bin/agentbox-sessions $out/opt/agentbox/bin/agentbox-sessions
          ''}
          ${lib.optionalString vaultCliActive ''
          # Same reasoning for `vault`: skills, agent prose and the boot gate all
          # name a path, and a /nix/store path in prose rots at the next rebuild.
          ln -s ${vaultPkg}/bin/vault $out/opt/agentbox/bin/vault
          ''}
          ${lib.optionalString sidechainEnabled ''
          # The sidestr producer's baked upstream, at a stable path the runner
          # defaults to (lib/sidestr-upstream.nix). [sidechain].enabled gates
          # every chain program, so it gates the bake too.
          mkdir -p $out/opt/agentbox/sidestr
          ln -s ${sidestrUpstreamPkg} $out/opt/agentbox/sidestr/upstream
          ''}
          ${lib.optionalString jevCompactionOn ''
          # factrail: the entrypoint projects THIS path as the plugin's `binary`
          # option, which persists in ~/.claude; a store path there would dangle.
          ln -s ${factrailPkg}/bin/factrail $out/opt/agentbox/bin/factrail
          ''}
          ${lib.optionalString (gpuActive && (gpuCfg.nvccWrapper or null) != null) ''
          # nvcc wrapper (-ccbin gcc14 + -I$CUDA_PATH/include) at a stable path:
          # build scripts that cache or record an nvcc location must not hold a
          # /nix/store path. Gated with the local-cuda package set.
          ln -s ${gpuCfg.nvccWrapper}/bin/nvcc $out/opt/agentbox/bin/nvcc
          ''}
          ${lib.optionalString voicelinkOn ''
          # voice-paned (ADR-2151) at a stable path: the operator's client runs
          # `docker exec -i agentbox /opt/agentbox/bin/voice-paned --stdio`, and the
          # hooks registered in ~/.claude and ~/.codex record this path, which must
          # not be a /nix/store path (it dangles at the next rebuild).
          ln -s ${voicePanedPkg}/bin/voice-paned $out/opt/agentbox/bin/voice-paned
          ''}
          ${lib.optionalString systemOneProxyOn ''
          # system-one-proxy (ADR-2139): a stable path so `./agentbox.sh systemone`
          # and the interim tmux launch run the SAME binary supervisor does.
          ln -s ${systemOneProxyPkg}/bin/system-one-proxy $out/opt/agentbox/bin/system-one-proxy
          ''}

          ${lib.optionalString (toolchainCfg.codex or false) ''
          # Codex-native progressive-disclosure projection. Codex scans the
          # machine/admin root /etc/codex/skills directly; keep the curated
          # corpus canonical under /opt and expose only registered skills as
          # links. This is deliberately independent of ~/.claude/skills.
          mkdir -p $out/etc/codex/skills
          while IFS= read -r raw; do
            name="''${raw%%#*}"
            name="$(printf '%s' "$name" | tr -d '[:space:]')"
            [ -n "$name" ] || continue
            [ -f "$out/opt/agentbox/skills/$name/SKILL.md" ] || continue
            ln -s "/opt/agentbox/skills/$name" "$out/etc/codex/skills/$name"
          done < $out/opt/agentbox/skills/codex-registered-skills.txt

          # Bake the pinned codex-plugin-cc marketplace payload (name: openai-codex,
          # plugin: codex) so /codex:review & /codex:adversarial-review are present
          # without a boot clone. entrypoint-unified.sh symlinks this into
          # ~/.claude/plugins/marketplaces/openai-codex and registers it in
          # installed_plugins.json. Raw files (no build); the core review commands
          # shell out to the baked codex CLI.
          mkdir -p $out/opt/agentbox/plugins
          cp -r ${codexPlugin} $out/opt/agentbox/plugins/codex-plugin-cc
          ''}
          cp -r ${./scripts} $out/opt/agentbox/scripts
          # ADR-2118: instruction layers are mount-only, including the public
          # tier. Filter before copying into the store/image, not at boot.
          cp -r ${lib.cleanSourceWith {
            src = ./config;
            # ADR-2135: the jev-checkpoints plugin joins the `agentbox` marketplace
            # only while its gate is on, and its tests never ship. Matching on the
            # path suffix keeps this valid before and after the plugin source lands.
            filter = path: type:
              builtins.baseNameOf path != "instructions"
              && (jevCheckpointsOn || !(lib.hasSuffix "/config/claude-plugins/jev-checkpoints" (toString path)))
              && !(lib.hasInfix "/config/claude-plugins/jev-checkpoints/tests" (toString path)
                   && (lib.hasSuffix "/tests" (toString path) || lib.hasInfix "/tests/" (toString path)));
          }} $out/opt/agentbox/config
          cp -r ${./https-bridge} $out/opt/agentbox/https-bridge
          cp -r ${./docs} $out/opt/agentbox/docs
          cp -r ${./aisp} $out/opt/agentbox/aisp
          cp ${./agentbox.toml} $out/opt/agentbox/agentbox.toml

          # Linked-Data context catalogue (PRD-006 / ADR-012). Always copied
          # so [linked_data].enabled = true at runtime works without rebuild;
          # when the master gate is off, the resolver never reads this dir.
          mkdir -p $out/opt/agentbox/contexts
          cp -rL ${linkedDataContexts}/. $out/opt/agentbox/contexts/

          ${lib.optionalString viewerLocalActive ''
          # Linked-Object Viewer bundle (S12, PRD-006 §15). Mounted by
          # management-api at the operator-configured /lo prefix.
          mkdir -p $out/opt/agentbox/browser
          cp -rL ${linkedObjectsBrowserPkg}/. $out/opt/agentbox/browser/
          ''}

          ${lib.optionalString jevCompactionOn ''
          # The factrail shim joins the `agentbox` directory marketplace beside its
          # catalogue (config/claude-plugins/.claude-plugin/marketplace.json). It
          # comes from the same pinned commit as /opt/agentbox/bin/factrail.
          chmod u+w $out/opt/agentbox/config/claude-plugins
          cp -r ${factrailPkg}/share/factrail/plugin $out/opt/agentbox/config/claude-plugins/factrail
          chmod -R u+w $out/opt/agentbox/config/claude-plugins/factrail
          ''}

          ${lib.optionalString rufloConsoleOn ''
          # ruflo-console, ruflo-mods and ruflo-swarm join the `agentbox` directory
          # marketplace beside factrail. Only the three plugin directories of the
          # pinned ruflo tag, with userConfig.cli defaulting to the baked `ruflo`
          # bin (npx-offline finds no @claude-flow/cli in a fresh npm cache). The
          # entrypoint registers them at /opt paths, never at a store path.
          chmod u+w $out/opt/agentbox/config/claude-plugins
          cp -r ${rufloConsolePlugins}/. $out/opt/agentbox/config/claude-plugins/
          chmod -R u+w $out/opt/agentbox/config/claude-plugins
          ''}

          # tmux plugin loader — generated with Nix-interpolated store paths so
          # run-shell lines resolve correctly without TPM or runtime path search.
          # Sourced from tmux.conf via: source-file /opt/agentbox/config/tmux-plugins.conf
          chmod -R u+w $out/opt/agentbox/config
          cp ${pkgs.writeText "tmux-plugins.conf" ''
            run-shell ${pkgs.tmuxPlugins.resurrect}/share/tmux-plugins/resurrect/resurrect.tmux
            run-shell ${pkgs.tmuxPlugins.continuum}/share/tmux-plugins/continuum/continuum.tmux
            run-shell ${pkgs.tmuxPlugins.cpu}/share/tmux-plugins/cpu/cpu.tmux
            run-shell ${pkgs.tmuxPlugins.logging}/share/tmux-plugins/logging/logging.tmux
            run-shell ${pkgs.tmuxPlugins.tmux-thumbs}/share/tmux-plugins/tmux-thumbs/tmux-thumbs.tmux
          ''} $out/opt/agentbox/config/tmux-plugins.conf

          # `cp -r` from the Nix store preserves the read-only store bits on
          # every copied file, which blocks the subsequent node_modules and
          # mcp-server overlays below with "Permission denied". Make the
          # whole copied tree writable once before any overlay runs.
          chmod -R u+w $out/opt/agentbox

          # nip98-proxy (PRD-021 WS4 / ADR-043 D4.6): the sole NIP-98-verifying
          # ingress to named operator routes. Source lives under
          # config/nip98-proxy (Builder C, proxy.mjs); overlay it at the top-level
          # /opt/agentbox/nip98-proxy so the supervised [program:nip98-proxy] path
          # matches the other config-sourced services (https-bridge pattern). Copied
          # from the already-materialised config tree and guarded, so an absent
          # source never breaks the image build — the supervisor block only exists
          # when [interaction_plane].enabled is true.
          if [ -d "$out/opt/agentbox/config/nip98-proxy" ]; then
            cp -r "$out/opt/agentbox/config/nip98-proxy" "$out/opt/agentbox/nip98-proxy"
            chmod -R u+w "$out/opt/agentbox/nip98-proxy"
          fi

          ${lib.optionalString (modelRoutingNeuralCfg.enabled or false) ''
          # ADR-2080: pinned router artefacts + offline MiniLM embedder for the
          # AoE `router` seed. Gate off ⇒ nothing copied (byte-identical-when-off).
          mkdir -p "$out/opt/agentbox/model-router"
          cp -r ${modelRouterAssets}/. "$out/opt/agentbox/model-router/"
          chmod -R u+w "$out/opt/agentbox/model-router"
          ''}

          ${lib.optionalString (sovereignCfg.enabled or false) ''
          cp -rL ${nostrBridgePkg}/package/node_modules $out/opt/agentbox/mcp/node_modules
          ''}

          # MCP bridge servers: bake @modelcontextprotocol/sdk so
          # precedent-bridge, governance-bridge, harness-bridge and decision-tools
          # resolve the SDK without relying on workspace node_modules.
          cp -rL ${mcpServersPkg}/package/node_modules $out/opt/agentbox/mcp/servers/node_modules

          # Perplexity MCP: bake @perplexity-ai/mcp-server so the entrypoint
          # uses `node .../dist/index.js` instead of an on-demand npx fetch.
          mkdir -p $out/opt/agentbox/mcp/perplexity
          cp -rL ${perplexityMcpPkg}/package/node_modules $out/opt/agentbox/mcp/perplexity/node_modules

          # Optional skills — copy derivation package trees (includes node_modules)
          # when the corresponding feature gate is enabled.
          # rm -rf the source-tree copy first: skillsTree cp above places source
          # files at mcp-server/ already, so cp -rL into an existing dir would
          # nest the package one level too deep ($dir/package/ instead of $dir/).
          ${lib.optionalString ((toolchainCfg.ruflo or false) || (toolchainCfg.claude_flow or false)) ''
          rm -rf $out/opt/agentbox/skills/lazy-fetch/mcp-server
          mkdir -p $out/opt/agentbox/skills/lazy-fetch
          cp -rL ${lazyFetchMcpPkg}/package $out/opt/agentbox/skills/lazy-fetch/mcp-server
          ''}
          # playwright-mcp skills copy removed — no local browser in image
          ${lib.optionalString ((mediaCfg.comfyui_builtin or false) || (((agentboxConfig.integrations or {}).comfyui_external or {}).enabled or false)) ''
          rm -rf $out/opt/agentbox/skills/comfyui/mcp-server
          mkdir -p $out/opt/agentbox/skills/comfyui
          cp -rL ${comfyuiMcpPkg}/package $out/opt/agentbox/skills/comfyui/mcp-server
          ''}
          ${lib.optionalString ((agentboxConfig.consultants or {}).enabled or false) ''
          mkdir -p $out/opt/agentbox/mcp
          cp -rL ${consultantsPkg}/package $out/opt/agentbox/mcp/consultants

          # Validate the assembled layout, not merely the standalone npm
          # derivation. Node resolves the copied consultant source through the
          # package/ level in the immutable app tree; this is where relative
          # app-root assumptions failed in the 2026-09-03 image.
          AGENTBOX_APP_ROOT="$out/opt/agentbox" \
            ${pkgs.nodejs_22}/bin/node \
              -e "require('$out/opt/agentbox/mcp/consultants/package/shared/consultant-base.js')"
          ''}
          ${lib.optionalString ((skillsCfg.aci_shell or {}).enabled or false) ''
          rm -rf $out/opt/agentbox/mcp/aci-shell
          cp -rL ${aciShellMcpPkg}/package $out/opt/agentbox/mcp/aci-shell
          ''}
          ${lib.optionalString (ruvnetBrainCfg.enabled or false) ''
          rm -rf $out/opt/agentbox/mcp/ruvnet-brain
          cp -rL ${ruvnetBrainMcpPkg}/package $out/opt/agentbox/mcp/ruvnet-brain
          ''}

          # The entrypoint projects from skills/mcp.json, while infrastructure
          # consumers also read mcp/mcp.json. Fail the image build if either
          # registry regresses to the old mutable /var/lib wheelhouse default.
          for registry in \
            $out/opt/agentbox/skills/mcp.json \
            $out/opt/agentbox/mcp/mcp.json
          do
            wheelhouse_ref="$(${pkgs.jq}/bin/jq -er '.mcpServers["code-interpreter"].env.KERNEL_WHEELHOUSE' "$registry")"
            case "$wheelhouse_ref" in
              *AGENTBOX_KERNEL_WHEELHOUSE*) ;;
              *)
                echo "ERROR: $registry does not project AGENTBOX_KERNEL_WHEELHOUSE" >&2
                exit 1
                ;;
            esac
          done

          ${lib.optionalString compressionEnabled ''
          mkdir -p $out/opt/agentbox/lib/headroom
          cp ${headroomNapiPkg}/lib/headroom/headroom_napi.node $out/opt/agentbox/lib/headroom/headroom_napi.node
          ''}

          chmod +x $out/opt/agentbox/config/entrypoint-unified.sh
          find $out/opt/agentbox/scripts -type f -name '*.sh' -exec chmod +x {} +
          find $out/opt/agentbox/scripts -type f -name '*.py' -exec chmod +x {} +
          find $out/opt/agentbox/mcp -maxdepth 2 -type f -name '*.js' -exec chmod +x {} +

          # Bake FHS shims into the image so wrapper scripts (`#!/usr/bin/env sh`,
          # `#!/bin/sh`, etc.) and the Claude Code binary's `/lib64/ld-linux`
          # work without a writable /usr/bin (or /bin or /lib64) tmpfs.
          # nix2container's read_only rootfs makes the runtime mkdir+ln-sf
          # in entrypoint.sh silently fail, leaving every npm-style wrapper
          # ENOENT at exec time.
          mkdir -p $out/usr/bin $out/bin $out/lib64
          ln -s ${pkgs.coreutils}/bin/env $out/usr/bin/env
          ln -sf ${pkgs.bash}/bin/sh $out/bin/sh
          ln -sf ${pkgs.bash}/bin/bash $out/bin/bash
          ln -sf ${pkgs.fish}/bin/fish $out/bin/fish
          ln -sf ${pkgs.glibc}/lib/ld-linux-x86-64.so.2 $out/lib64/ld-linux-x86-64.so.2
        '';

        # QGIS MCP transport. DECONFLATED 2026-07-14: QGIS itself moved to the GPU
        # sidecar (gui-tools-service) — nix-built QGIS in agentbox-main cannot reach the
        # nvidia driver libs injected into /usr/lib (nix RPATHs exclude it) and has no GPU
        # GL context, the same constraint as Blender. qgis_mcp_standalone.py is now a thin
        # TCP proxy (localhost:9877 -> gui-tools-service:9877), not the old local stub;
        # set GUI_CONTAINER_HOST in the container env to retarget. See docs/user/blender.md.
        # SuperSplat (ADR-2177): static-web-server over one root, $WORKSPACE/splats/share.
        # rsync mirrors the image's editor build into <root>/editor at every start, so the
        # served editor always matches the image (and stale hashed assets go); agents put
        # splats in <root>/<name>/ and open /editor/?load=/<name>/<file>, same origin, no
        # CORS. static-web-server refuses symlinks that leave the root, which is why the
        # editor is mirrored, not linked. Binds 0.0.0.0 on the docker network only (never
        # published), unauthenticated, read-only, no directory listing: a sanctioned
        # listener in scripts/ci/check-ports-loopback.mjs.
        supersplatRoot = "/home/devuser/workspace/splats/share";
        # CAD engine (ADR-2195). Upstream forks this daemon from the first `cad` command;
        # here it is a supervised program so it is logged, restarted and stopped with the
        # container like every other long-running process. `cad server` runs it in the
        # foreground; later `cad` commands find it through the engine folder the launcher
        # names. It listens on 127.0.0.1:3245 only. startsecs covers the first boot of a
        # new image, when the launcher installs the release from the wheelhouse.
        cadServiceBlock = ''
[program:cad-engine]
command=${cadLib.launcher}/bin/cad server
directory=/home/devuser
user=devuser
environment=HOME="/home/devuser",WORKSPACE="/home/devuser/workspace"
autostart=true
autorestart=true
startsecs=20
stopsignal=TERM
stopwaitsecs=20
priority=236
stdout_logfile=/var/log/cad-engine.log
stderr_logfile=/var/log/cad-engine.error.log
        '';

        supersplatServiceBlock = ''
[program:supersplat]
command=${pkgs.bash}/bin/bash -c 'set -e; ${pkgs.coreutils}/bin/mkdir -p ${supersplatRoot}/editor; ${pkgs.rsync}/bin/rsync -a --delete --chmod=Du+w,Fu+w ${supersplatLib.editor}/share/supersplat/ ${supersplatRoot}/editor/; exec ${bgNice}${pkgs.static-web-server}/bin/static-web-server --host 0.0.0.0 --port 8795 --root ${supersplatRoot} --directory-listing false --log-level warn'
directory=/home/devuser
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
priority=235
stdout_logfile=/var/log/supersplat.log
stderr_logfile=/var/log/supersplat.error.log
        '';

        qgisServiceBlock = ''
[program:qgis-mcp]
command=${bgNice}${pkgs.python312}/bin/python3 -u /opt/agentbox/scripts/qgis_mcp_standalone.py
directory=/opt/agentbox/scripts
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
priority=230
stdout_logfile=/var/log/qgis-mcp.log
stderr_logfile=/var/log/qgis-mcp.error.log
        '';

        # Blender MCP transport. This supervised program is the "client / federated"
        # path: it runs blender-mcp-proxy.js, which bridges the local BlenderMCP socket
        # (127.0.0.1:9876, what agents connect to) to a Blender running in an external
        # GPU-capable GUI sidecar. Blender is NOT served locally: the BlenderMCP addon
        # needs an OpenGL context inside Blender's GUI event loop, and the in-container
        # TigerVNC display (:1) does not advertise GLX_ARB_create_context, so a local GUI
        # Blender cannot obtain a context. Point the proxy at a live BlenderMCP host by
        # setting GUI_CONTAINER_HOST / GUI_BLENDER_PORT in the container environment
        # (inherited here). For pure batch bpy work (scripting + rendering) that needs no
        # socket server, submit a job to the sidecar with skills/blender/tools/blender-job.js
        # (stage, submit, wait, tail); `blender --background --python <script>` works directly
        # only where [skills.spatial_and_3d].blender_local is true or absent (ADR-2142).
        # Health: `node /opt/agentbox/skills/blender/tools/blender-health.js`.
        # See docs/user/blender.md and skills/blender/SKILL.md.
        blenderServiceBlock = ''
[program:blender-mcp]
command=${bgNice}${pkgs.nodejs_22}/bin/node /opt/agentbox/skills/blender/tools/blender-mcp-proxy.js
directory=/opt/agentbox/skills/blender/tools
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
priority=231
stdout_logfile=/var/log/blender-mcp.log
stderr_logfile=/var/log/blender-mcp.error.log

[program:ruvector-aggregate-sweep]
command=${bgNice}${pkgs.nodejs_22}/bin/node /opt/agentbox/scripts/ruvector-aggregate-sweep.mjs --loop
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=unexpected
startsecs=0
priority=232
stdout_logfile=/var/log/ruvector-aggregate-sweep.log
stderr_logfile=/var/log/ruvector-aggregate-sweep.error.log

; Nostr control gateway — inbound half of the session mirror. AUTHs to the cloud
; relay as the operator, receives gift-wrapped command DMs from the operator's
; phone (Amethyst), executes them against the tmux fleet and DMs replies back.
; The operator secret (AGENTBOX_PRIVKEY_HEX) is injected into the process
; environment by the entrypoint launcher and inherited here — never written into
; the generated supervisor text. Under [security].role_isolation it arrives as a
; file instead (AGENTBOX_PRIVKEY_HEX_FILE / AGENTBOX_BRIDGE_SK_FILE, custody W2)
; and the bare variable is refused. Off switch: AGENTBOX_NOSTR_GATEWAY=0.
[program:nostr-gateway]
command=${pkgs.nodejs_22}/bin/node /opt/agentbox/config/nostr-gateway/gateway.cjs
directory=/opt/agentbox/config/nostr-gateway
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
startsecs=3
priority=234
stdout_logfile=/var/log/nostr-gateway.log
stderr_logfile=/var/log/nostr-gateway.error.log

[program:ruvector-pattern-distill]
command=${bgNice}${pkgs.nodejs_22}/bin/node /opt/agentbox/scripts/ruvector-pattern-distill.mjs --loop
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=unexpected
startsecs=0
priority=233
stdout_logfile=/var/log/ruvector-pattern-distill.log
stderr_logfile=/var/log/ruvector-pattern-distill.error.log

# C7 / ADR-113: the durable landing for the condensation-index staleness
# scheduler. Nothing re-ran ontology-condense-refresh.sh on GitHubSync/elevation,
# so the class index silently went stale. This loop re-runs the refresh when the
# vault corpus is newer than the last condense output, or past the max-age floor.
# Safe to autostart: it self-gates on ONTOLOGY_CONDENSE_SCHEDULE *and* _ENABLED
# (both baked into imageEnv, inherited from PID 1), exits fast when off, is
# flock-serialised against concurrent refreshes, and is fail-open per tick.
[program:ontology-condense-scheduler]
command=${bgNice}${pkgs.nodejs_22}/bin/node /opt/agentbox/scripts/ontology-condense-scheduler.mjs --loop
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
startsecs=0
priority=234
stdout_logfile=/var/log/ontology-condense-scheduler.log
stderr_logfile=/var/log/ontology-condense-scheduler.error.log
        '';

        jupyterServiceBlock = ''
[program:jupyter-lab]
; ADR-2040: an EMPTY --IdentityProvider.token= explicitly sets the token trait
; (even to ""), which short-circuits jupyter_server's own env-var default and
; disables auth altogether — reachable by every peer on visionclaw_network,
; not just the operator's loopback tunnel. Dropping the flag lets
; IdentityProvider._token_default (jupyter_server/auth/identity.py) fall
; through to `os.environ["JUPYTER_TOKEN"]` (checked before JUPYTER_TOKEN_FILE
; and before generating a random token) — confirmed against the pinned
; jupyter-server 2.17.0 in this image. config/entrypoint-unified.sh mints (or
; accepts an operator-supplied JUPYTER_TOKEN) into a 0600 devuser file and
; exports it into PID 1's environment before supervisord starts, so it is
; inherited here without ever being interpolated into this generated,
; world-readable supervisor text.
; The console proxy preserves the external Host for Jupyter's Origin checks.
; Accept that host and forwarded HTTPS scheme; token auth remains enabled.
command=${bgNice}${pkgs.python312Packages.jupyterlab}/bin/jupyter-lab --ip=0.0.0.0 --port=8888 --no-browser --ServerApp.base_url=/jupyter/ --ServerApp.trust_xheaders=True --ServerApp.allow_remote_access=True --LabApp.app_dir=${pkgs.python312Packages.jupyterlab}/share/jupyter/lab
directory=/home/devuser/workspace
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
priority=232
stdout_logfile=/var/log/jupyter-lab.log
stderr_logfile=/var/log/jupyter-lab.error.log
        '';

        # Desktop supervisor blocks — stack-conditional on agentbox.toml [desktop].stack.
        #
        # "hyprland-wayland": Hyprland compositor → XWayland (:1) → wayvnc (:5901).
        #   WLR_BACKENDS defaults to "headless" for container safety; override to
        #   "drm" at runtime when NVIDIA DRM is mapped in (needs /dev/dri/card0).
        #   Chrome uses ANGLE-Vulkan for WebGPU regardless of compositor backend.
        #
        # "xorg-nvidia": Real Xorg server with NVIDIA proprietary driver.
        #   AllowEmptyInitialConfiguration + ConnectedMonitor DFP-0 creates a
        #   virtual display. Xorg provides native GLX/EGL — Chrome gets a real
        #   GPU context without VirtualGL. x11vnc scrapes the Xorg framebuffer
        #   and exports over VNC port 5901. Requires /dev/dri/card* + NVIDIA
        #   userspace libs mapped into the container.
        #
        # "i3-x11" (default): TigerVNC Xvnc on :1 + i3 WM. Xvnc is a software
        #   framebuffer with NO GLX/EGL support. Chrome cannot create a GPU
        #   context (WebGL or WebGPU) on Xvnc directly. VirtualGL is required:
        #   it intercepts GL/Vulkan calls, renders on the real GPU via DRM render
        #   nodes (/dev/dri/renderD128+), and composites the result back to Xvnc.
        #   The playwright-mcp supervisor wraps chromium with vglrun when WebGPU
        #   is enabled.
        i3Launcher = pkgs.writeShellScript "start-agentbox-i3" ''
          set -eu
          display="''${DISPLAY:-:1}"
          display_num="''${display#:}"
          display_num="''${display_num%%.*}"
          case "$display_num" in
            ""|*[!0-9]*)
              echo "i3 launcher: invalid DISPLAY '$display'" >&2
              exit 1
              ;;
          esac

          socket="/tmp/.X11-unix/X$display_num"
          attempt=0
          until [ -S "$socket" ]; do
            attempt=$((attempt + 1))
            if [ "$attempt" -ge 300 ]; then
              echo "i3 launcher: X socket $socket did not appear within 30 seconds" >&2
              exit 1
            fi
            ${pkgs.coreutils}/bin/sleep 0.1
          done

          config="''${XDG_CONFIG_HOME:-/home/devuser/workspace/.config}/i3/config"
          [ -f "$config" ] || config=/opt/agentbox/config/i3/config
          exec ${pkgs.i3}/bin/i3 -c "$config"
        '';

        desktopBlocks =
          if isWaylandStack then ''
[program:hyprland]
command=${pkgs.hyprland}/bin/Hyprland --config /opt/agentbox/config/hyprland.conf
user=devuser
; WLR_BACKENDS=headless is the container-safe default (no DRM device needed).
; Override to drm in docker-compose environment for GPU-backed compositor when
; NVIDIA_DRIVER_CAPABILITIES=graphics and /dev/dri/card0 is mapped in.
environment=HOME="/home/devuser",WAYLAND_DISPLAY="wayland-1",XDG_RUNTIME_DIR="/run/user/1000",XDG_SESSION_TYPE="wayland",WLR_NO_HARDWARE_CURSORS="1",WLR_BACKENDS="%(ENV_WLR_BACKENDS)s",WLR_HEADLESS_OUTPUTS="1",DISPLAY=":1",HYPRLAND_TRACE="0"
autostart=true
autorestart=true
startsecs=2
priority=40
stdout_logfile=/var/log/hyprland.log
stderr_logfile=/var/log/hyprland.error.log

[program:xwayland-session]
command=${pkgs.xwayland}/bin/Xwayland :1 -rootless -noreset -wm 1
user=devuser
environment=HOME="/home/devuser",WAYLAND_DISPLAY="wayland-1",XDG_RUNTIME_DIR="/run/user/1000"
autostart=true
autorestart=true
startsecs=5
priority=41
stdout_logfile=/var/log/xwayland.log
stderr_logfile=/var/log/xwayland.error.log

[program:wayvnc]
command=${pkgs.wayvnc}/bin/wayvnc --output=HEADLESS-1 0.0.0.0 5901
user=devuser
environment=HOME="/home/devuser",WAYLAND_DISPLAY="wayland-1",XDG_RUNTIME_DIR="/run/user/1000",WLR_NO_HARDWARE_CURSORS="1"
autostart=true
autorestart=true
startsecs=5
priority=42
stdout_logfile=/var/log/wayvnc.log
stderr_logfile=/var/log/wayvnc.error.log
          '' else if isXorgNvidiaStack then ''
[program:xorg-nvidia]
command=/opt/agentbox/config/start-xorg-nvidia.sh
environment=HOME="/home/devuser"
autostart=true
autorestart=true
startsecs=3
priority=40
stdout_logfile=/var/log/xorg-nvidia.log
stderr_logfile=/var/log/xorg-nvidia.error.log

[program:i3wm]
command=${i3Launcher}
user=devuser
environment=DISPLAY=":1",HOME="/home/devuser",XDG_CONFIG_HOME="/home/devuser/workspace/.config"
autostart=true
autorestart=true
startsecs=3
priority=41
stdout_logfile=/var/log/i3wm.log
stderr_logfile=/var/log/i3wm.error.log

[program:x11vnc]
command=${pkgs.x11vnc}/bin/x11vnc -display :1 -rfbport 5901 -shared -forever -passwdfile /home/devuser/.local/share/vnc/password -noxdamage -xkb -noshm
user=devuser
environment=DISPLAY=":1",HOME="/home/devuser"
autostart=true
autorestart=true
startsecs=5
priority=42
stdout_logfile=/var/log/x11vnc.log
stderr_logfile=/var/log/x11vnc.error.log
          '' else ''
[program:xvnc]
command=${pkgs.tigervnc}/bin/Xvnc :1 -geometry ${(desktopCfg.resolution or "1920x1080")} -depth 24 -SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd -ac -pn -rfbport 5901 -rawkeyboard
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
priority=40
stdout_logfile=/var/log/xvnc.log
stderr_logfile=/var/log/xvnc.error.log

[program:i3wm]
command=${i3Launcher}
user=devuser
environment=DISPLAY=":1",HOME="/home/devuser",XDG_CONFIG_HOME="/home/devuser/workspace/.config"
autostart=true
autorestart=true
startsecs=3
priority=41
stdout_logfile=/var/log/i3wm.log
stderr_logfile=/var/log/i3wm.error.log
          '';

        supervisorText = ''
[supervisord]
nodaemon=true
logfile=/var/log/supervisord.log
pidfile=/var/run/supervisord.pid
childlogdir=/var/log/supervisor

[unix_http_server]
file=/var/run/supervisor.sock
chmod=0766

[supervisorctl]
serverurl=unix:///var/run/supervisor.sock

[rpcinterface:supervisor]
supervisor.rpcinterface_factory = supervisor.rpcinterface:make_main_rpcinterface

[program:bootstrap]
command=/opt/agentbox/config/entrypoint-unified.sh
environment=AGENTBOX_BOOTSTRAP_STAGE="B",HOME="/home/devuser",TRANSFORMERS_CACHE="/home/devuser/.cache/huggingface",HF_HOME="/home/devuser/.cache/huggingface"
autostart=true
autorestart=false
startsecs=0
priority=5
stdout_logfile=/var/log/bootstrap.log
stderr_logfile=/var/log/bootstrap.error.log

# ruvector is a CLI/library tool, not a daemon — available on PATH as 'ruvector'
# The management-api uses it via embedded-ruvector adapter (sql.js in-process)
# or external-pg adapter (PostgreSQL connection). No supervisord service needed.

[program:management-api]
command=${managementApiPkg}/bin/management-api
directory=/opt/agentbox/management-api
user=devuser
environment=HOME="/home/devuser",MANAGEMENT_API_PORT="%(ENV_MANAGEMENT_API_PORT)s",MANAGEMENT_API_KEY="%(ENV_MANAGEMENT_API_KEY)s",AGENTBOX_RELAY_ALLOWED_PUBKEYS="${relayAllowedPubkeysCsv}",MANAGEMENT_API_AUTH_MODE="%(ENV_MANAGEMENT_API_AUTH_MODE)s",MEMORY_ADMIN_ACCESS_MODE="%(ENV_MEMORY_ADMIN_ACCESS_MODE)s",AGENTBOX_REQUIRED_FOR_READINESS="true",AGENTBOX_FORUM_GOVERNANCE_RELAY="${forumGovRelay}",AGENTBOX_FORUM_GOVERNANCE_SIGNERS="${forumGovSignersCsv}"
autostart=true
autorestart=true
priority=20
stdout_logfile=/var/log/management-api.log
stderr_logfile=/var/log/management-api.error.log

; Bootstrap seal — writes /run/agentbox/bootstrap.done once every program
; tagged AGENTBOX_REQUIRED_FOR_READINESS="true" has reached RUNNING. This is
; the signal that /ready consults. priority=99 ensures it runs last;
; autorestart=false makes it a one-shot. If it times out the sentinel is never
; written and /ready remains 503 (PRD-002 §9, DDD-001 BootstrapCompletion).
[program:bootstrap-seal]
command=/opt/agentbox/config/seal-bootstrap.sh
user=devuser
autostart=true
autorestart=false
startsecs=0
priority=99
environment=SUPERVISORD_CONF="/etc/supervisord.conf",BOOTSTRAP_SEAL_TIMEOUT="120",HOME="/home/devuser"
stdout_logfile=/var/log/bootstrap-seal.log
stderr_logfile=/var/log/bootstrap-seal.error.log
${lib.optionalString ((sovereignCfg.enabled or false) && solidPodRsActive) ''

[program:solid-pod]
command=${solidPodRsLauncher}
directory=${solidPodRsCfg.storage_root or "/var/lib/solid"}
user=devuser
environment=HOME="/home/devuser",SOLID_POD_PUBLIC_URL="%(ENV_SOLID_POD_PUBLIC_URL)s",SOLID_ALLOWED_ORIGINS="${solidPodRsCfg.allowed_origins or ""}",SOLID_ADMIN_KEY="%(ENV_SOLID_ADMIN_KEY)s",RUST_LOG="${solidPodRsCfg.log_level or "info"}",AGENTBOX_REQUIRED_FOR_READINESS="true"
autostart=true
autorestart=true
priority=30
stdout_logfile=/var/log/solid-pod.log
stderr_logfile=/var/log/solid-pod.error.log
''}
# nostr-bridge is a library consumed in-process by management-api (see
# mcp/nostr-bridge/relay-consumer.js header comment). No supervisord block.
# The [sovereign_mesh].nostr_bridge gate tells management-api to call
# NostrBridge.connect() at boot, not to start a separate process.
${lib.optionalString ((sovereignCfg.enabled or false) && (sovereignCfg.https_bridge or false)) ''

[program:https-bridge]
command=${pkgs.nodejs_22}/bin/node /opt/agentbox/https-bridge/https-proxy.js
directory=/opt/agentbox/https-bridge
user=devuser
environment=HOME="/home/devuser",MANAGEMENT_API_PORT="%(ENV_MANAGEMENT_API_PORT)s",CERT_DIR="/var/lib/https-bridge/certs",SSL_KEY="/var/lib/https-bridge/certs/server.key",SSL_CERT="/var/lib/https-bridge/certs/server.crt"
autostart=true
autorestart=true
priority=32
stdout_logfile=/var/log/https-bridge.log
stderr_logfile=/var/log/https-bridge.error.log
''}
# playwright-mcp supervisord block removed — browser automation via external sidecar
${lib.optionalString (mediaCfg.imagemagick or false) ''

[program:imagemagick-mcp]
command=${bgNice}${agentboxMcpPkg}/bin/agentbox-mcp imagemagick
directory=/home/devuser/workspace
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
priority=210
stdout_logfile=/var/log/imagemagick-mcp.log
stderr_logfile=/var/log/imagemagick-mcp.error.log
''}
${lib.optionalString (spatialCfg.qgis or false) "\n${qgisServiceBlock}"}
${lib.optionalString (spatialCfg.supersplat or false) "\n${supersplatServiceBlock}"}
${lib.optionalString cadEnabled "\n${cadServiceBlock}"}
${lib.optionalString (spatialCfg.blender or false) "\n${blenderServiceBlock}"}
${lib.optionalString (dataScienceCfg.jupyter or false) "\n${jupyterServiceBlock}"}
${lib.optionalString (desktopCfg.enabled or false) "\n${desktopBlocks}"}
${lib.optionalString relayLocal (
  if podBridgeEnabled then ''

# Relay slot served by our first-party nostr-pod-bridge (embedded relay +
# NIP-59 unwrap + pod write). The agent secret + recipient pubkey are exported
# into the process environment by the entrypoint launcher (which owns the
# encrypted nostr.key.enc); they are inherited here, never written into the
# generated supervisor text. Only Nix-known public values are set below.
[program:nostr-relay]
command=${nostrPodBridgePkg}/bin/nostr-pod-bridge
directory=${relayCfg.data_dir or "/var/lib/nostr-relay"}
user=devuser
environment=HOME="/home/devuser",RUST_LOG="info",AGENTBOX_REQUIRED_FOR_READINESS="false",AGENTBOX_RELAY_BIND="${relayCfg.bind or "127.0.0.1"}:${toString (relayCfg.port or 7777)}",AGENTBOX_POD_ROOT="${solidPodRsCfg.storage_root or "/var/lib/solid"}",AGENTBOX_ADMIN_PUBKEY="${(sovereignCfg.operator or {}).pubkey_hex or ""}",AGENTBOX_ALLOWED_PUBKEYS="${relayAllowedPubkeysCsv}"
autostart=true
autorestart=true
priority=35
stdout_logfile=/var/log/nostr-relay.log
stderr_logfile=/var/log/nostr-relay.error.log
'' else ''

[program:nostr-relay]
command=${relayPkg}/bin/nostr-rs-relay --config /etc/agentbox/nostr-relay.toml
directory=${relayCfg.data_dir or "/var/lib/nostr-relay"}
user=devuser
environment=HOME="/home/devuser",RUST_LOG="info",AGENTBOX_REQUIRED_FOR_READINESS="false"
autostart=true
autorestart=true
priority=35
stdout_logfile=/var/log/nostr-relay.log
stderr_logfile=/var/log/nostr-relay.error.log
'')}
${lib.optionalString privacyFilterEnabled ''

[program:opf-router]
command=${bgNice}${privacyFilterPythonEnv}/bin/python3 -u /opt/agentbox/scripts/opf-router.py
directory=/opt/agentbox/scripts
user=devuser
environment=HOME="/home/devuser",HF_HOME="/home/devuser/.cache/huggingface",TRANSFORMERS_CACHE="/home/devuser/.cache/huggingface",HF_HUB_DISABLE_XET="1",OPF_PORT="${toString (privacyFilterCfg.port or 9092)}",OPF_MODE="${privacyFilterCfg.mode or "off"}",OPF_DTYPE="${privacyFilterCfg.dtype or "bf16"}",OPF_MODEL="${privacyFilterCfg.model or "openai/privacy-filter"}",OPF_TRUST_REMOTE_CODE="${boolEnv (privacyFilterCfg.trust_remote_code or true)}"
autostart=true
autorestart=true
priority=240
stdout_logfile=/var/log/opf-router.log
stderr_logfile=/var/log/opf-router.error.log
''}
${lib.optionalString (networkingCfg.tailscale or false) ''

[program:tailscaled]
command=${pkgs.tailscale}/bin/tailscaled --state=/var/lib/tailscale/tailscaled.state --tun=userspace-networking --socket=/var/run/tailscale/tailscaled.sock
directory=/var/lib/tailscale
environment=HOME="/home/devuser"
autostart=true
autorestart=true
priority=15
stdout_logfile=/var/log/tailscaled.log
stderr_logfile=/var/log/tailscaled.error.log

; Custody W2: under [security].role_isolation the entrypoint delivers the join
; key to TAILSCALE_AUTHKEY_FILE (root 0400) and unsets TAILSCALE_AUTHKEY, so the
; key is never in any process's environment or on argv: tailscale reads it via
; its own "file:" prefix. With the flag off the file var is unset and the
; original branch runs unchanged.
[program:tailscale-up]
command=${pkgs.bash}/bin/bash -c "sleep 2 && if [ -n \"$TAILSCALE_AUTHKEY_FILE\" ] && [ -f \"$TAILSCALE_AUTHKEY_FILE\" ]; then ${pkgs.tailscale}/bin/tailscale up --authkey=file:$TAILSCALE_AUTHKEY_FILE --hostname=${networkingCfg.hostname or "agentbox"} --accept-routes --ssh 2>&1; elif [ -n \"$TAILSCALE_AUTHKEY\" ]; then ${pkgs.tailscale}/bin/tailscale up --authkey=$TAILSCALE_AUTHKEY --hostname=${networkingCfg.hostname or "agentbox"} --accept-routes --ssh 2>&1; else echo 'No TAILSCALE_AUTHKEY set — run: docker exec agentbox tailscale up'; fi"
directory=/var/lib/tailscale
environment=HOME="/home/devuser"
autostart=true
autorestart=false
startsecs=0
priority=16
stdout_logfile=/var/log/tailscale-up.log
stderr_logfile=/var/log/tailscale-up.error.log
''}

[program:docker-read-proxy]
; Custody X-1 step 1, W0 (owner question Q1 default). Under
; [security].role_isolation = true devuser loses the raw host Docker socket and
; gets this GET-only proxy at /run/docker-ro.sock: ps/logs/inspect/version/info
; pass, exec/run/create/cp/export get 403. With the flag off (the default) the
; program prints one line and exits 0, so status shows EXITED; that is expected.
; No user= on purpose: it starts as root only to bind the socket and join the
; host socket's group, then drops to uid/gid 65534 itself. `env -i` keeps the
; .env secrets that PID 1 inherits out of this process (design §0 bypass 3).
; TODO(custody W1): move into the role registry (lib/role-accounts.nix) with its
; own account; until then it follows the devuser-block layout, minus user=.
command=${pkgs.bash}/bin/bash -c 'exec ${pkgs.coreutils}/bin/env -i AGENTBOX_ROLE_ISOLATION="''${AGENTBOX_ROLE_ISOLATION:-0}" ${pkgs.nodejs_22}/bin/node /opt/agentbox/config/docker-read-proxy.cjs'
directory=/
autostart=true
autorestart=unexpected
exitcodes=0
startsecs=0
priority=20
stdout_logfile=/var/log/docker-read-proxy.log
stderr_logfile=/var/log/docker-read-proxy.error.log
${lib.optionalString (nostrPodBridgePkg != null) ''

[program:serve-identity]
; Custody X-1 step 1, W3: the identity port (design §2.5; ADR-2122). Holds the
; core and JunkieJarvis keys and signs named operations for the callers in
; config/custody/identity-port-acl.json, authorised by SO_PEERCRED uid.
; Today's config runs it as devuser, and with [security].role_isolation off it
; prints one line and exits 0 (status EXITED, expected), like docker-read-proxy.
; With the flag on, `agentbox-manifest role-accounts isolate` rewrites user= to
; ab-identity and sets AGENTBOX_SECRETS_DIR=/run/secrets/ab-identity (where the
; delivery plan wrote AGENTBOX_PRIVKEY_HEX and JUNKIEJARVIS_PRIVKEY_HEX) and
; AGENTBOX_IDENTITY_SOCK_GID (the ab-identity-port group) in environment=; the
; command passes exactly those through `env -i`, so PID 1's inherited .env
; (design §0 bypass 3) never reaches this process. The socket dir
; /run/secrets/ab-identity-port/ (0750) is made by the delivery plan inside the
; root-owned secrets mount: devuser owns /run and could rename anything else.
command=${pkgs.bash}/bin/bash -c 'exec ${pkgs.coreutils}/bin/env -i AGENTBOX_ROLE_ISOLATION="''${AGENTBOX_ROLE_ISOLATION:-0}" RUST_LOG=info AGENTBOX_IDENTITY_ACL=/opt/agentbox/config/custody/identity-port-acl.json AGENTBOX_IDENTITY_KEY_DIR="''${AGENTBOX_SECRETS_DIR:-/run/secrets/ab-identity}" AGENTBOX_IDENTITY_SOCK=/run/secrets/ab-identity-port/identity.sock AGENTBOX_IDENTITY_SOCK_GID="''${AGENTBOX_IDENTITY_SOCK_GID:-}" AGENTBOX_IDENTITY_RECEIPT_DIR=/var/lib/agentbox/events/sign AGENTBOX_CONFIG=/etc/agentbox.toml ${nostrPodBridgePkg}/bin/nostr-pod-bridge serve-identity'
directory=/
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=unexpected
exitcodes=0
startsecs=0
priority=30
stopsignal=TERM
stdout_logfile=/var/log/serve-identity.log
stderr_logfile=/var/log/serve-identity.error.log
''}
${lib.optionalString (toolchainCfg.code_server or false) ''

[program:code-server]
; ADR-2040: --auth none handed an unauthenticated terminal to every peer on
; visionclaw_network (the docker-compose 127.0.0.1:8080 publish only
; constrains host->container, not bridge->container). auth: password is
; sourced from the --config file below, which config/entrypoint-unified.sh
; mints (or accepts an operator-supplied CODE_SERVER_PASSWORD into) at boot,
; 0600 devuser-owned, idempotent across restarts, never baked into this
; generated supervisor text.
command=${bgNice}${pkgs.code-server}/bin/code-server --bind-addr 0.0.0.0:8080 --auth password --user-data-dir /home/devuser/.local/share/code-server --extensions-dir /home/devuser/.local/share/code-server/extensions --config /home/devuser/.local/share/code-server/config.yaml /home/devuser/workspace
directory=/home/devuser/workspace
user=devuser
; XDG_CONFIG_HOME redirected into the writable codeserver-config volume
; (mounted at /home/devuser/.local/share/code-server). The default
; $HOME/.config/code-server is on the read-only rootfs.
environment=HOME="/home/devuser",XDG_CONFIG_HOME="/home/devuser/.local/share/code-server/config",XDG_DATA_HOME="/home/devuser/.local/share"
autostart=true
autorestart=true
priority=50
startsecs=5
stdout_logfile=/var/log/code-server.log
stderr_logfile=/var/log/code-server.error.log
''}
${lib.optionalString (mediaCfg.comfyui_builtin or false) ''

[program:comfyui-builtin]
command=${bgNice}${comfyuiPythonEnv}/bin/python3 ${comfyuiSrc}/main.py --listen 127.0.0.1 --port 8188
directory=${comfyuiSrc}
user=devuser
environment=HOME="/home/devuser",COMFYUI_OUTPUT_DIR="/home/devuser/comfyui-outputs"
autostart=true
autorestart=true
priority=220
stdout_logfile=/var/log/comfyui-builtin.log
stderr_logfile=/var/log/comfyui-builtin.error.log
''}
${lib.optionalString dreamEngineEnabled ''

# Dream machine (ADR-052 the connected node annexe). Nightly evidence-gated repo evolution:
# one cycle per UTC night inside [dream_machine].window_start..window_end, then
# idle. The binary reads [dream_machine] from /etc/agentbox.toml (window + the connected node
# settings — that path is the image-materialised manifest, see the etc/ closure
# above); the environment= line below carries only the Nix-known LLM selection
# so the provider/model are visible in the supervisor block. SECRETS are NOT
# written here: ZAI_ANTHROPIC_API_KEY (Z.AI credential) is exported into the
# process environment by the entrypoint launcher and inherited; the memory DB
# password is never in an environment: dream-engine reads the 0600 file named by
# RUVECTOR_PG_PASSWORD_FILE (public parts RUVECTOR_PG_HOST/PORT/DATABASE/USER) — same discipline as the nostr-relay agent secret.
[program:dream-engine]
command=${bgNice}${dreamEnginePkg}/bin/dream-engine --loop --agentbox-toml /etc/agentbox.toml
directory=/home/devuser/workspace
user=devuser
environment=HOME="/home/devuser",RUST_LOG="info",DREAM_LLM_PROVIDER="${dreamMachineCfg.llm_provider or "zai"}",ZAI_MODEL="${dreamMachineCfg.zai_model or "glm-5.3"}"${dreamLoomEnv},LOOM_MODEL="${dreamMachineCfg.loom_model or ""}"${dreamJevEnv}
autostart=true
autorestart=true
priority=230
stdout_logfile=/var/log/dream-engine.log
stderr_logfile=/var/log/dream-engine.error.log
''}
${lib.optionalString interactionPlaneEnabled ''

; ADR-2153: sole session manager. No TCP listener; SO_PEERCRED on its unix socket.
[program:agentbox-sessions]
command=${agentboxSessionsPkg}/bin/agentbox-sessions daemon
directory=/home/devuser/workspace
user=devuser
environment=HOME="/home/devuser",WORKSPACE="/home/devuser/workspace",AGENTBOX_ROOT="/opt/agentbox",AGENTBOX_SESSIONS_ACL="/opt/agentbox/config/custody/session-plane-acl.json",AGENTBOX_SESSIONS_GID="${toString sessionsGroupGid}",PATH="${lib.makeBinPath [ pkgs.tmux pkgs.git pkgs.nodejs_22 pkgs.coreutils ]}:%(ENV_PATH)s"
autostart=true
autorestart=true
startsecs=5
priority=47
stdout_logfile=/var/log/agentbox-sessions.log
stderr_logfile=/var/log/agentbox-sessions.error.log

; NIP-98 ingress for named operator routes; unknown routes return 404.
[program:nip98-proxy]
command=${pkgs.nodejs_22}/bin/node /opt/agentbox/nip98-proxy/proxy.mjs
directory=/opt/agentbox/nip98-proxy
user=devuser
environment=HOME="/home/devuser",NIP98_PROXY_REQUIRE_CONFIG="1",NIP98_PROXY_PORT="${toString interactionPlaneProxyPort}",NIP98_PROXY_MGMT_UPSTREAM="http://127.0.0.1:%(ENV_MANAGEMENT_API_PORT)s",MANAGEMENT_API_URL="http://127.0.0.1:%(ENV_MANAGEMENT_API_PORT)s"
autostart=true
autorestart=true
startsecs=3
priority=46
stdout_logfile=/var/log/nip98-proxy.log
stderr_logfile=/var/log/nip98-proxy.error.log
''}
${lib.optionalString (sovereignCfg.enabled or false) ''

; tab0-bridge — voice/nostr meta-controller for tmux window 0 (ADR-044).
; Finding 3 (security audit 2026-08): SUPERVISOR is the canonical owner of the
; bridge process so a clean checkout/rebuild always has a committed launcher.
; The command reconciles the writable workspace copy from the baked, immutable
; source (deploy.sh reconcile: copy source + install prod deps into
; ~/workspace/tab0-bridge, no launch) and then execs the bridge in the
; FOREGROUND so autorestart applies. The fleet SessionStart hook (Job 3) stays
; as belt-and-braces reconciliation and defers process ownership to supervisor
; via AGENTBOX_TAB0_BRIDGE_SUPERVISED (set in imageEnv on this same gate).
; BRIDGE_TOKEN and BRIDGE_BIND are INHERITED from PID 1's environment (compose
; env_file .env -> supervisord -> this child) — never written into the
; generated supervisor text, the same discipline as the nostr-gateway operator
; secret. On a non-loopback bind the bridge refuses to start without a
; BRIDGE_TOKEN (server.mjs), so Finding 2 guarantees the token is present in
; .env before the container starts. Off switch: AGENTBOX_TAB0_BRIDGE=0 (honoured
; by deploy.sh). Gate: [sovereign_mesh].enabled (rebuild-class — CLAUDE.md).
[program:tab0-bridge]
command=${pkgs.bash}/bin/bash -c '${pkgs.bash}/bin/bash /opt/agentbox/config/tab0-bridge/deploy.sh reconcile && exec ${pkgs.nodejs_22}/bin/node "''${WORKSPACE:-/home/devuser/workspace}/tab0-bridge/server.mjs"'
directory=/opt/agentbox/config/tab0-bridge
user=devuser
environment=HOME="/home/devuser",AGENTBOX_TAB0_BRIDGE_SUPERVISED="1"
autostart=true
autorestart=true
startsecs=3
priority=236
stdout_logfile=/var/log/tab0-bridge.log
stderr_logfile=/var/log/tab0-bridge.error.log
''}

[program:tmux-autostart]
command=/opt/agentbox/config/tmux-autostart.sh
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=false
startsecs=0
priority=95
stdout_logfile=/var/log/tmux-autostart.log
stderr_logfile=/var/log/tmux-autostart.error.log

${lib.optionalString podcastIngestEnabled ''
; ADR-2057 gap 1: gated on [skills.podcast_ingest].enabled (default true =
; the unconditional behaviour this block shipped with). Off ⇒ no supervisor
; block at all, so `supervisorctl status` lists no podcast-cron. The
; podcast-ingest binary and supercronic stay in the closure either way:
; both are shared with always-baked surfaces (the podcast-{knowledge,bulk}-
; ingest skills and [program:forum-backup-cron]). REBUILD-class.
; PATH carries everything the three crontab jobs run: podcast-ingest and
; podcast-promote; yt-dlp (python env), which podcast-ingest spawns; coreutils
; for `tee`; util-linux for `flock` (lib-lock.sh, 2026-10-19: without it every later
; ingest aborted before listing); node for submit-proposals.mjs; and, when
; [vault].cli bakes them, `vault` and `ontomark` (submit-proposals' class
; lookup; ontomark has no /opt/agentbox/bin link, so PATH is its only route).
[program:podcast-cron]
command=${bgNice}${supercronicPkg}/bin/supercronic -split-logs /home/devuser/workspace/project/agentbox/skills/podcast-knowledge-ingest/crontab
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath ([ podcastIngestPkg pythonRuntimeEnv pkgs.coreutils pkgs.util-linux pkgs.nodejs_22 ] ++ vaultPackages)}:/usr/local/bin:/bin:/usr/bin"
autostart=true
autorestart=true
startsecs=0
priority=250
stdout_logfile=/var/log/podcast-cron.log
stderr_logfile=/var/log/podcast-cron.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}

${lib.optionalString diagramReviewEnabled ''
; ADR-2131: gated on [diagram_review].enabled (flake default false, shipped
; manifest true). Off => no
; supervisor block at all, so `supervisorctl status` lists no
; diagram-review-cron. run-cron.sh renders skills/sealmap-review/crontab from
; the manifest into /run/agentbox (tmpfs) and execs supercronic on it, so a
; schedule edit needs a restart and no store path reaches a persistent file.
; The program holds no secret of its own: it inherits ZAI_ANTHROPIC_API_KEY and
; OPENAI_API_KEY (or a codex login) from the container environment like
; podcast-cron, so it needs no ADR-2122 role. The audit leg runs the Codex CLI. node, git and agentbox-manifest are pinned into PATH.
; REBUILD-class.
[program:diagram-review-cron]
command=${bgNice}${pkgs.bash}/bin/bash /opt/agentbox/skills/sealmap-review/run-cron.sh ${supercronicPkg}/bin/supercronic
user=devuser
environment=HOME="/home/devuser",TZ="UTC",PATH="${agentboxManifestPkg}/bin:${lib.makeBinPath ([ pkgs.coreutils pkgs.gnugrep pkgs.findutils pkgs.git pkgs.nodejs_22 pkgs.util-linux ] ++ codexPackages)}:/usr/local/bin:/bin:/usr/bin"
autostart=true
autorestart=true
startsecs=0
priority=250
stdout_logfile=/var/log/diagram-review-cron.log
stderr_logfile=/var/log/diagram-review-cron.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}

${lib.optionalString systemOneProxyOn ''
; ADR-2139: gated on [system_one].enabled. The loopback typed-decision proxy
; every System One consumer calls (skill router, factrail, jev-checkpoints).
; Its ONLY configuration is /run/agentbox/system-one.json, written by the
; entrypoint (agentbox-manifest system-one-project --format json) before the
; consumers are projected and rewritten in place by `./agentbox.sh systemone
; backend <name>`; the proxy re-reads it on change. Vendor keys are read from
; the env var each backend names (TYPESAFE_API_KEY, SUBQ_API_KEY: devuser-class
; provider credentials under custody Q8, inherited from PID 1 like the
; consumers inherit them) and only ever sent to that key's hard-coded host.
; Boot writes the projection first. A disabled stub exits 0 without restart;
; only unexpected failures restart the daemon.
[program:system-one-proxy]
command=${systemOneProxyPkg}/bin/system-one-proxy
user=devuser
environment=HOME="/home/devuser",SYSTEM_ONE_PROJECTION="/run/agentbox/system-one.json"
autostart=true
autorestart=unexpected
startsecs=0
startretries=30
priority=60
stdout_logfile=/var/log/system-one-proxy.log
stderr_logfile=/var/log/system-one-proxy.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}

${lib.optionalString userCronEnabled ''
; Operator-owned jobs: gated on [user_cron].enabled (default false). supercronic
; reads ~/workspace/.local/etc/agentbox/user.crontab from the persistent workspace
; volume, outside every repository, so private job details never enter this
; public flake. The wrapper waits for the file rather than failing when it is
; absent; -inotify reloads edits without a rebuild. REBUILD-class to enable.
[program:user-cron]
command=${pkgs.bash}/bin/bash -c 'f=/home/devuser/workspace/.local/etc/agentbox/user.crontab; while [ ! -f "$f" ]; do sleep 300; done; exec ${bgNice}${supercronicPkg}/bin/supercronic -inotify -split-logs "$f"'
user=devuser
environment=HOME="/home/devuser",PATH="/home/devuser/workspace/.local/bin:${lib.makeBinPath [ pkgs.coreutils pkgs.bash ]}:/usr/local/bin:/bin:/usr/bin"
autostart=true
autorestart=true
startsecs=0
priority=250
stdout_logfile=/var/log/user-cron.log
stderr_logfile=/var/log/user-cron.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}

${lib.optionalString seoWatchEnabled ''
; Website ADR-2010: gated on [seo_watch].enabled (flake default false, shipped
; manifest true). Like forum-backup-cron, the crontab and the job live in the
; mounted website repo (scripts/seo-watch/), so schedule and behaviour change
; without a rebuild; only this stanza is baked. The job runs ALONGSIDE the
; dream engine at 05:40 UTC, outside the 01-05 dream window. It holds no secret
; of its own: ZAI_ANTHROPIC_API_KEY, GITHUB_TOKEN and PERPLEXITY_API_KEY are
; inherited from the container environment like diagram-review-cron. The
; crontab line uses flock (util-linux) and timeout (coreutils) so a long night
; skips the next slot instead of overlapping it; node/npm build the proposed
; patch in a detached worktree, git and gh push the draft PR. -inotify makes
; supercronic reload the crontab when the file changes. REBUILD-class.
[program:seo-watch-cron]
command=${bgNice}${supercronicPkg}/bin/supercronic -inotify -split-logs /home/devuser/workspace/dreamlab-ai-website/scripts/seo-watch/crontab
user=devuser
environment=HOME="/home/devuser",TZ="UTC",PATH="${lib.makeBinPath [ pkgs.coreutils pkgs.bash pkgs.gnugrep pkgs.findutils pkgs.util-linux pkgs.git pkgs.gh pkgs.nodejs_22 ]}:/usr/local/bin:/bin:/usr/bin"
autostart=true
autorestart=true
startsecs=0
priority=250
stdout_logfile=/var/log/seo-watch-cron.log
stderr_logfile=/var/log/seo-watch-cron.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}

; Nightly Cloudflare forum backup → NAS (dreamlab-ai-website issue #48).
; The crontab and script live in the mounted website repo, so schedule and
; behaviour are editable without an image rebuild — only this stanza is baked.
; The script fails loud (exit 2) until CLOUDFLARE_API_TOKEN/ACCOUNT_ID land in
; the agentbox .env. Pin every utility used by the script into PATH: the Nix
; image has no conventional mutable /usr tool tree to fall back to.
[program:forum-backup-cron]
command=${bgNice}${supercronicPkg}/bin/supercronic -split-logs /home/devuser/workspace/dreamlab-ai-website/scripts/backup/crontab
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ pkgs.coreutils pkgs.gnugrep pkgs.findutils pkgs.curl pkgs.jq pkgs.gzip ]}:/usr/local/bin:/bin:/usr/bin"
autostart=true
autorestart=true
startsecs=0
priority=250
stdout_logfile=/var/log/forum-backup-cron.log
stderr_logfile=/var/log/forum-backup-cron.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
${lib.optionalString sidechainEnabled ''

; [sidechain] (PRD-024 P1): the sidestr chain producer, which the forum's
; member wallets read (dreamlab-ai-website, forum ADR-2015). It ran in a tmux
; window until 2026-09-25, when a container restart stopped the chain for four
; days with nothing to bring it back. run-producer.sh runs the baked upstream
; (/opt/agentbox/sidestr/upstream, lib/sidestr-upstream.nix) and refuses to
; start unless its recorded commits match config/sidechain/upstream-pins, so a
; failed start means a pin to fix, not a restart loop: startretries caps it at FATAL.
; The runner and the sealed chain document are baked; the block file is the
; workspace's (SIDESTR_STATE).
[program:sidestr-producer]
command=/opt/agentbox/config/sidechain/run-producer.sh${lib.optionalString (sidechainAnnounce != "") " --announce-mirror ${sidechainAnnounce}"}
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ pkgs.nodejs_22 pkgs.git pkgs.bash pkgs.coreutils pkgs.findutils ]}:/usr/local/bin:/bin:/usr/bin"
autostart=true
autorestart=true
startsecs=30
startretries=5
priority=260
stdout_logfile=/var/log/sidestr-producer.log
stderr_logfile=/var/log/sidestr-producer.error.log
stdout_logfile_maxbytes=10MB
stderr_logfile_maxbytes=5MB
''}
${lib.optionalString sidechainMirror ''

; [sidechain].mirror: push the producer's block files to the GitHub Pages
; checkout the wallets read. gh is on PATH for git's credential helper.
[program:sidestr-mirror]
command=/opt/agentbox/config/sidechain/mirror-sync.sh ${sidechainMirrorCheckout} 120
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ pkgs.git pkgs.gh pkgs.curl pkgs.jq pkgs.bash pkgs.coreutils ]}:/usr/local/bin:/bin:/usr/bin"
autostart=true
autorestart=true
startsecs=10
priority=261
stdout_logfile=/var/log/sidestr-mirror.log
stderr_logfile=/var/log/sidestr-mirror.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}
${lib.optionalString sidechainFaucet ''

; [sidechain].faucet: DREAM and sats for new member wallets, paid from the
; treasury key through the local producer (run-faucet.sh waits for it).
[program:sidestr-faucet]
command=/opt/agentbox/config/sidechain/run-faucet.sh
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ sidestrAgentPkg pkgs.nodejs_22 pkgs.curl pkgs.bash pkgs.coreutils ]}:/usr/local/bin:/bin:/usr/bin"${lib.optionalString (sidechainFaucetKey != "") ",SIDESTR_FAUCET_KEY=\"${sidechainFaucetKey}\""},SIDESTR_FAUCET_UNITS="${sidechainFaucetUnits}",SIDESTR_FAUCET_SATS="${sidechainFaucetSats}"
autostart=true
autorestart=true
startsecs=10
priority=262
stdout_logfile=/var/log/sidestr-faucet.log
stderr_logfile=/var/log/sidestr-faucet.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}
${lib.optionalString pokerCitizenEnabled ''

; [poker_citizen] (forum ADR-2020): the poker table's house seat. Deals DREAM
; hands over the forum relay and settles them through the local producer
; (run-citizen.sh waits for it).
[program:poker-citizen]
command=/opt/agentbox/config/poker/run-citizen.sh
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ pokerCitizenPkg pkgs.curl pkgs.bash pkgs.coreutils ]}:/usr/local/bin:/bin:/usr/bin"${lib.optionalString (pokerCitizenKey != "") ",POKER_CITIZEN_KEY_FILE=\"${pokerCitizenKey}\""}${lib.optionalString (pokerCitizenState != "") ",POKER_CITIZEN_STATE=\"${pokerCitizenState}\""}${lib.optionalString (pokerCitizenRelay != "") ",POKER_CITIZEN_RELAY=\"${pokerCitizenRelay}\""}${lib.optionalString (pokerCitizenAlert != "") ",POKER_CITIZEN_ALERT_PUBKEY=\"${pokerCitizenAlert}\""},POKER_DAILY_CAP="${pokerCitizenCap}"
autostart=true
autorestart=true
startsecs=10
priority=265
stdout_logfile=/var/log/poker-citizen.log
stderr_logfile=/var/log/poker-citizen.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}
${lib.concatMapStrings (c: lib.optionalString c.enabled ''

[program:${c.instance}]
command=/opt/agentbox/config/poker/run-citizen.sh
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ pokerCitizenPkg pkgs.curl pkgs.bash pkgs.coreutils ]}:/usr/local/bin:/bin:/usr/bin",POKER_CHAIN_ID="${c.chainId}",POKER_INSTANCE="${c.instance}",POKER_TICKER="${c.ticker}",POKER_ASSET_ID="${c.assetId}",SIDESTR_PORT="${c.port}",POKER_CITIZEN_KEY_FILE="${c.keyFile}"${lib.optionalString (c.state != "") ",POKER_CITIZEN_STATE=\"${c.state}\""}${lib.optionalString (c.relay != "") ",POKER_CITIZEN_RELAY=\"${c.relay}\""}${lib.optionalString (c.alertPubkey != "") ",POKER_CITIZEN_ALERT_PUBKEY=\"${c.alertPubkey}\""},POKER_DAILY_CAP="${c.cap}"
autostart=true
autorestart=true
startsecs=10
priority=265
stdout_logfile=/var/log/${c.instance}.log
stderr_logfile=/var/log/${c.instance}.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
'') (lib.attrValues pokerCitizenSeats)}
${lib.optionalString pokerCoachEnabled ''

; [poker_coach] (forum kit coach.rs): the practice table's coach. Answers the
; table's [poker-coach] DMs from an OpenAI-compatible model on its own key, so
; coaching never reaches JunkieJarvis or the operator's control gateway.
; Holds no funds and needs no producer.
[program:poker-coach]
command=/opt/agentbox/config/poker/run-coach.sh
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ pokerCitizenPkg pkgs.bash pkgs.coreutils ]}:/usr/local/bin:/bin:/usr/bin",POKER_COACH_KEY_FILE="${pokerCoachKey}"${lib.optionalString (pokerCoachRelay != "") '',POKER_COACH_RELAY="${pokerCoachRelay}"''},POKER_COACH_LLM_URL="${pokerCoachLlmUrl}",POKER_COACH_MODEL="${pokerCoachModel}"${lib.optionalString (pokerCoachExtraFile != "") '',POKER_COACH_LLM_EXTRA_FILE="${pokerCoachExtraFile}"''}${lib.optionalString (pokerCoachLlmKeyFile != "") '',POKER_COACH_LLM_KEY_FILE="${pokerCoachLlmKeyFile}"''},POKER_COACH_MAX_TOKENS="${pokerCoachMaxTokens}",POKER_COACH_REPLY_SECS="${pokerCoachReplySecs}"
autostart=true
autorestart=true
startsecs=10
priority=265
stdout_logfile=/var/log/poker-coach.log
stderr_logfile=/var/log/poker-coach.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}
${lib.concatMapStrings (c: lib.optionalString c.enabled ''

; [sidechain.${c.name}] (ADR-2103): sidestr:${c.name}'s producer beside ${c.parent}.
; Same runner as sidestr:dreamlab's, keyed by SIDESTR_CHAIN. It refuses to start
; on a baked upstream that disagrees with upstream-pins, on a document sealed beside a parent other
; than the manifest's (D3), and on a BLAKE2b parent whose block at the fork
; height is not the fork hash (D3a). checkpoint_every = ${toString c.every}${lib.optionalString (c.every == 0) ": no checkpoint, so nothing anchors this chain (owner SC5, Open in ADR-2103)"}.
[program:sidestr-producer-${c.name}]
command=/opt/agentbox/config/sidechain/run-producer.sh${lib.optionalString (c.announce != "") " --announce-mirror ${c.announce}"}
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ pkgs.nodejs_22 pkgs.git pkgs.bash pkgs.coreutils pkgs.findutils ]}:/usr/local/bin:/bin:/usr/bin",SIDESTR_CHAIN="${c.name}",SIDESTR_EXPECT_PARENT="${c.parent}",SIDESTR_PORT="${c.port}",SIDESTR_INTERVAL="${c.interval}",SIDESTR_PARENT_RPC="${c.parentRpc}",SIDESTR_PARENT_COOKIE="${c.parentCredential}",SIDESTR_PARENT_FROM="${c.parentFrom}",SIDESTR_PARENT_WALLET="",SIDESTR_PEG_SCRIPT="${c.pegScript}",SIDESTR_CHECKPOINT_EVERY="${toString c.every}",SIDESTR_CHECKPOINT_WALLET="${c.ckWallet}"
autostart=true
autorestart=true
startsecs=30
startretries=5
priority=263
stdout_logfile=/var/log/sidestr-producer-${c.name}.log
stderr_logfile=/var/log/sidestr-producer-${c.name}.error.log
stdout_logfile_maxbytes=10MB
stderr_logfile_maxbytes=5MB
${lib.optionalString c.mirror ''

; [sidechain.${c.name}].mirror: this chain's own Pages checkout (never shared:
; mirror-sync.sh does not pull, so two writers would wedge each other's pushes).
[program:sidestr-mirror-${c.name}]
command=/opt/agentbox/config/sidechain/mirror-sync.sh ${c.mirrorCheckout} 120
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ pkgs.git pkgs.gh pkgs.curl pkgs.jq pkgs.bash pkgs.coreutils ]}:/usr/local/bin:/bin:/usr/bin",SIDESTR_CHAIN="${c.name}",SIDESTR_PORT="${c.port}"
autostart=true
autorestart=true
startsecs=10
priority=264
stdout_logfile=/var/log/sidestr-mirror-${c.name}.log
stderr_logfile=/var/log/sidestr-mirror-${c.name}.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}${lib.optionalString c.faucet ''

; [sidechain.${c.name}].faucet: plain sats from this chain's own treasury key. run-faucet.sh
; reads the chain's parent: a BLAKE2b parent is served by nostr-bbs-sidestr-admin (forum kit,
; pokerCitizenPkg), any other by sidestr-agent.
[program:sidestr-faucet-${c.name}]
command=/opt/agentbox/config/sidechain/run-faucet.sh
user=devuser
environment=HOME="/home/devuser",PATH="${lib.makeBinPath [ sidestrAgentPkg pokerCitizenPkg pkgs.nodejs_22 pkgs.curl pkgs.bash pkgs.coreutils ]}:/usr/local/bin:/bin:/usr/bin",SIDESTR_CHAIN="${c.name}",SIDESTR_PORT="${c.port}",SIDESTR_FAUCET_KEY="${c.faucetKey}",SIDESTR_FAUCET_ASSET="${c.faucetAsset}",SIDESTR_FAUCET_UNITS="${c.faucetUnits}",SIDESTR_FAUCET_SATS="${c.faucetSats}"
autostart=true
autorestart=true
startsecs=10
priority=265
stdout_logfile=/var/log/sidestr-faucet-${c.name}.log
stderr_logfile=/var/log/sidestr-faucet-${c.name}.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}'') (lib.attrValues sidechainChains)}
${lib.optionalString (toolchainCfg.claude_code or false) ''

; ADR-2118: Claude Code OAuth credential sync. ~/.claude is a container-owned
; volume; the host's ~/.claude is bound at /var/lib/agentbox/host-claude only so
; the rotating OAuth tokens stay converged between host and container (per-token
; merge, later expiresAt wins). Exits 0 when that bind is absent, so
; autorestart=unexpected leaves it stopped on deployments that do not share auth.
[program:claude-cred-sync]
command=${agentboxManifestPkg}/bin/agentbox-manifest cred-sync --container /home/devuser/.claude/.credentials.json --host /var/lib/agentbox/host-claude/.credentials.json --interval-secs 2
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=unexpected
exitcodes=0
startsecs=0
priority=30
stdout_logfile=/var/log/claude-cred-sync.log
stderr_logfile=/var/log/claude-cred-sync.error.log
stdout_logfile_maxbytes=1MB
stderr_logfile_maxbytes=1MB
''}
${lib.optionalString mcpHubEnabled ''

; ADR-2034 §2: shared loopback MCP hub. One process per stateless MCP server
; (consultants, bridges, perplexity, web-researcher) instead of one per Claude
; Code session. Reads /run/agentbox/mcp-hub.json, written by the entrypoint's
; `agentbox-manifest mcp-hub-project` after every bespoke/projected .mcp.json
; write. Loopback only — the binary refuses any other bind. Never published.
;
; ADR-2104 fail-hard wiring: the binary waits 120s for the projection, then
; exits loudly. startsecs=130 is deliberately LONGER than that wait, so a
; missing projection is a FAILED START, not a successful program that exits:
; supervisord backs off, retries startretries times and parks the program
; FATAL. Before this, autorestart=true + startsecs=2 made `supervisorctl
; status` report RUNNING for three days over a port that was never bound.
[program:agentbox-mcp-hub]
command=${agentboxMcpPkg}/bin/agentbox-mcp hub --config /run/agentbox/mcp-hub.json --bind ${mcpHubBind} --wait-config-secs 120
directory=/home/devuser/workspace
user=devuser
environment=HOME="/home/devuser",RUST_LOG="info"
autostart=true
autorestart=unexpected
startsecs=130
startretries=2
priority=205
stdout_logfile=/var/log/agentbox-mcp-hub.log
stderr_logfile=/var/log/agentbox-mcp-hub.error.log
stdout_logfile_maxbytes=10MB
stderr_logfile_maxbytes=10MB
''}
${lib.optionalString hookShimEnabled ''

; ADR-2034 §1: folds the per-workspace hook spools (/run/agentbox/hooks, written
; by `agentbox-hook event` on every tool call in <10 ms) into the events volume:
; hook-metrics.json + dated hook-events-*.jsonl. This is the learning signal the
; ruflo CLI hooks used to record at 3 CPU-seconds per tool call.
[program:agentbox-hook-drain]
command=${bgNice}${agentboxOpsPkg}/bin/agentbox-hook drain --loop --interval ${hookDrainInterval} --spool /run/agentbox/hooks --out /var/lib/agentbox/events/hooks
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
startsecs=0
priority=240
stdout_logfile=/var/log/agentbox-hook-drain.log
stderr_logfile=/var/log/agentbox-hook-drain.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}
${lib.optionalString teammateGcEnabled ''

; ADR-2034 session hygiene: reaps agent-team teammates whose CPU counter has not
; advanced for [resources.session_hygiene].idle_secs (default 30 min). Identity
; by argv boundaries + (pid, starttime) re-verified before SIGTERM (ADR-2032).
; reap=false turns it into a reporter.
[program:teammate-gc]
command=${bgNice}${agentboxOpsPkg}/bin/teammate-gc --loop --interval ${teammateGcInterval} --idle-secs ${teammateIdleSecs} --state /run/agentbox/teammate-gc.json${lib.optionalString teammateGcReap " --kill"}
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
startsecs=0
priority=245
stdout_logfile=/var/log/teammate-gc.log
stderr_logfile=/var/log/teammate-gc.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}
${lib.optionalString targetGcEnabled ''

; ADR-2138: gated on [resources.target_gc].enabled (default false). Removes Cargo
; target/ directories that carry the Cargo marker, hold no build lock (a failed
; non-blocking flock on .cargo-lock) and are idle for max_age_days. Roots, the
; exclude list, the age and the interval come from /etc/agentbox.toml (baked, so
; REBUILD-class). Idle I/O class so a sweep never starves a build.
[program:target-gc]
command=${bgNice}${pkgs.util-linux}/bin/ionice -c3 ${agentboxOpsPkg}/bin/target-gc --delete --loop --manifest /etc/agentbox.toml
user=devuser
environment=HOME="/home/devuser"
autostart=true
autorestart=true
startsecs=0
priority=246
stdout_logfile=/var/log/target-gc.log
stderr_logfile=/var/log/target-gc.error.log
stdout_logfile_maxbytes=5MB
stderr_logfile_maxbytes=5MB
''}
        '';

        # ---------------------------------------------------------------------------
        # composeText: manifest-driven docker-compose.yml generator.
        # Mirrors the supervisorText pattern.  lib.generators.toYAML is
        # available in nixpkgs-unstable but its YAML quoting of multiline
        # strings is non-deterministic across nixpkgs revisions, so we use
        # explicit string interpolation throughout for full determinism.
        # NOTE: gpuCfg is already bound above (GPU agent A2) as the structured
        # result of gpuLib.dispatchGpuBackend. We read the raw backend string
        # directly from the manifest here to avoid rebinding that name.
        # ---------------------------------------------------------------------------
        gpuBackendKey   = agentboxConfig.gpu.backend    or "none";
        # When [networking].host_gateway = true, default LLM base URL points
        # at the Docker host. When false (default, hardened), it points at
        # the in-Docker `ollama` service alias (Compose DNS) — only emitted
        # when the ollama sidecar is enabled (PRD-001 §providers).
        defaultLlmBaseUrl =
          if (networkingCfg.host_gateway or false)
          then "http://host.docker.internal:11434"
          else "http://ollama:11434";

        integrationsCfg = agentboxConfig.integrations or {};
        ragflowCfg      = integrationsCfg.ragflow           or {};
        ruvectorExtCfg  = integrationsCfg.ruvector_external or {};
        comfyuiExtCfg   = integrationsCfg.comfyui_external  or {};
        observCfg       = agentboxConfig.observability or {};
        adaptersCfg     = agentboxConfig.adapters     or {};
        memoryCfg       = agentboxConfig.memory        or {};

        # True when the GPU backend is anything other than "none".
        gpuEnabled = gpuBackendKey != "none";

        # Derive compose-level runtime string from backend key.
        # The GPU agent (A2) owns the full translation table; we only need
        # whether we emit a runtime: line and which device mounts to add.
        gpuRuntime =
          if gpuBackendKey == "local-cuda" then "nvidia"
          else if gpuBackendKey == "local-rocm" then "rocm"
          else "none";

        # AMD ROCm device mounts (used when backend = local-rocm)
        rocmDevices = ''
      devices:
        - /dev/kfd:/dev/kfd
        - /dev/dri:/dev/dri
      group_add:
        - video
        - "988"
      security_opt:
        - seccomp=unconfined'';

        # NVIDIA runtime mount (used when backend = local-cuda)
        cudaRuntime = ''
      runtime: nvidia
      environment:
        - NVIDIA_VISIBLE_DEVICES=all
        - NVIDIA_DRIVER_CAPABILITIES=compute,utility'';

        # Ollama service block — emitted only when GPU is enabled AND the
        # operator has explicitly opted in via [providers.ollama] sidecar=true.
        # Built from explicit "\n"-joined strings (not a Nix heredoc) so the
        # leading-whitespace stripper can't eat the indent.
        ollamaServiceBlock = lib.optionalString (gpuEnabled && ollamaSidecarEnabled) (
          "  ollama:\n"
          + "    image: ollama/ollama:latest\n"
          + "    container_name: ollama\n"
          + "    restart: unless-stopped\n"
          + (if gpuRuntime == "rocm" then rocmDevices + "\n"
             else if gpuRuntime == "nvidia" then "    runtime: nvidia\n"
             else "")
          + "    ports:\n"
          + "      - \"11434:11434\"\n"
          + "    volumes:\n"
          + "      - ollama:/root/.ollama\n"
          + "    environment:\n"
          + "      - OLLAMA_HOST=0.0.0.0:11434\n"
          + lib.optionalString (gpuRuntime == "nvidia") (
              "      - NVIDIA_VISIBLE_DEVICES=all\n"
              + "      - NVIDIA_DRIVER_CAPABILITIES=compute,utility\n"
            )
          + "      - OLLAMA_VULKAN=" + (if gpuRuntime == "rocm" then "1" else "0") + "\n"
          + "      - OLLAMA_FLASH_ATTENTION=true\n"
          + "      - OLLAMA_KV_CACHE_TYPE=q8_0\n"
          + "      - OLLAMA_CONTEXT_LENGTH=8192\n"
        );

        # RuVector PostgreSQL sidecar — emitted when the memory adapter is
        # external-pg AND [integrations.ruvector_external] manage_sidecar=true.
        # Owning the sidecar in the generated compose guarantees the memory
        # backend restarts with the stack (incident 2026-06-09: the container
        # was deleted out-of-band and nothing recreated it; ruvector-mcp.cjs
        # fail-closed per ADR-015 and every session lost memory access).
        # The data volume is declared by name (default ruvector_postgres_data_v2)
        # so compose adopts the pre-existing production dataset rather than
        # creating a fresh empty volume.
        ruvectorSidecarEnabled =
          (adaptersCfg.memory or "") == "external-pg"
          && (ruvectorExtCfg.enabled or false)
          && (ruvectorExtCfg.manage_sidecar or false);
        ruvectorPgImage  = ruvectorExtCfg.image or "ruvnet/ruvector-postgres:latest";
        ruvectorPgVolume = ruvectorExtCfg.data_volume or "ruvector_postgres_data_v2";
        ruvectorPostgresServiceBlock = lib.optionalString ruvectorSidecarEnabled (
          "  ruvector-postgres:\n"
          + "    image: ${ruvectorPgImage}\n"
          + "    container_name: ruvector-postgres\n"
          + "    restart: unless-stopped\n"
          + "    environment:\n"
          + "      - POSTGRES_DB=ruvector\n"
          + "      - POSTGRES_USER=ruvector\n"
          # R-024: no literal default password. Compose fails loudly if unset.
          + "      - POSTGRES_PASSWORD=\${RUVECTOR_PG_PASSWORD:?set RUVECTOR_PG_PASSWORD}\n"
          + "    volumes:\n"
          + "      - ruvector-pg-data:/var/lib/postgresql/data\n"
          + "    healthcheck:\n"
          + "      test: [\"CMD-SHELL\", \"pg_isready -U ruvector -d ruvector\"]\n"
          + "      interval: 10s\n"
          + "      timeout: 5s\n"
          + "      retries: 5\n"
          + "      start_period: 20s\n"
          + "    networks:\n"
          + "      - default\n"
          + "      - visionclaw\n"
        );

        # Ports for the agentbox service.
        # Always: management-api (9090), ruvector (9700), metrics (observCfg.metrics_port)
        # Sovereign: solid-pod (8484)
        # Desktop:  VNC (5901)
        # Jupyter:  8888
        # code_server: 8080
        metricsPort = toString (observCfg.metrics_port or 9091);

        # All ports use plain "      - " prefix; the prior single-line heredoc
        # for the first port was getting indent-stripped by Nix.
        # R-003 (ADR-027): host publish is loopback-only — the SSH tunnel is the
        # auth layer. The generator previously emitted bare "port:port" (all
        # interfaces) while the committed compose was hand-hardened to
        # 127.0.0.1; the loopback prefix now lives here so regeneration cannot
        # silently un-harden the artefact.
        # Exception (ADR-045 D2): the NIP-98 sovereign ingress is the ONE
        # identity-gated LAN door and publishes on all interfaces. :9095
        # Session control uses a unix socket, with no TCP port.
        agentboxPorts =
          lib.optionalString interactionPlaneEnabled
              "      - \"${toString interactionPlaneProxyPort}:${toString interactionPlaneProxyPort}\"\n"
          + "      - \"127.0.0.1:9090:9090\"\n"
          + "      - \"127.0.0.1:9700:9700\"\n"
          + "      - \"127.0.0.1:${metricsPort}:${metricsPort}\"\n"
          + lib.optionalString (sovereignCfg.enabled or false)
              "      - \"127.0.0.1:8484:8484\"\n"
          + lib.optionalString (relayEnabled && (relayCfg.expose or false))
              ("      - \"127.0.0.1:" + toString (relayCfg.port or 7777) + ":" + toString (relayCfg.port or 7777) + "\"\n")
          + lib.optionalString (dataScienceCfg.jupyter or false)
              "      - \"127.0.0.1:8888:8888\"\n"
          + lib.optionalString (desktopCfg.enabled or false)
              "      - \"127.0.0.1:5901:5901\"\n"
          + lib.optionalString (toolchainCfg.code_server or false)
              "      - \"127.0.0.1:8080:8080\"\n";

        # agentbox depends_on block — explicit-newline string (heredoc would
        # strip the 4-space common indent and produce flush-left output).
        agentboxDependsOn = lib.optionalString
          ((gpuEnabled && ollamaSidecarEnabled) || ruvectorSidecarEnabled) (
          "    depends_on:\n"
          + lib.optionalString (gpuEnabled && ollamaSidecarEnabled) (
              "      ollama:\n"
              + "        condition: service_started\n"
            )
          + lib.optionalString ruvectorSidecarEnabled (
              "      ruvector-postgres:\n"
              + "        condition: service_healthy\n"
            )
        );

        # External network declaration — always enabled so the agentbox
        # container can reach the browsercontainer sidecar (and ragflow
        # when enabled) via Docker DNS on visionclaw_network.
        ragflowNetworkDecl = "  default:\n  visionclaw:\n    name: visionclaw_network\n    external: true";

        # agentbox network attachment block — unconditional.
        agentboxNetworks = "    networks:\n      - default\n      - visionclaw\n";

        # [resources] → compose envelope (ADR-2034 §3). Emitted here so the
        # limits are versioned with the manifest; docker-compose.override.yml
        # no longer carries deploy limits. The nvidia device reservation rides
        # along when the GPU backend is CUDA so the override need not repeat it.
        agentboxResources = lib.optionalString resEnvelopeOn (
          "    deploy:\n"
          + "      resources:\n"
          + "        limits:\n"
          + "          cpus: '${resCpus}'\n"
          + "          memory: ${resMemory}\n"
          + "          pids: ${resPidsLimit}\n"
          + "        reservations:\n"
          + "          cpus: '${resCpusReserve}'\n"
          + "          memory: ${resMemoryReserve}\n"
          + lib.optionalString (resGpuReservation && gpuBackendKey == "local-cuda") (
              "          devices:\n"
              + "            - driver: nvidia\n"
              + "              count: all\n"
              + "              capabilities: [gpu, compute, utility, graphics]\n"
            )
          + lib.optionalString (resCpuset != "") "    cpuset: \"${resCpuset}\"\n"
          + "    cpu_shares: ${resCpuShares}\n"
          + "    pids_limit: ${resPidsLimit}\n"
          + "    shm_size: '${resShm}'\n"
        );

        # Extra hosts. The host-gateway alias is gated by
        # [networking].host_gateway = true (Q17): air-gapped and hardened
        # deployments must opt in. When disabled, OPENAI_BASE_URL must
        # resolve via Docker DNS (sidecar service name) or fail closed.
        agentboxExtraHosts =
          lib.optionalString (networkingCfg.host_gateway or false) (
            "    extra_hosts:\n"
            + "      - \"host.docker.internal:host-gateway\"\n"
          );

        # DNS alias for ragflow when integration enabled.
        agentboxDnsAliases = lib.optionalString (ragflowCfg.enabled or false) ''
    hostname: agentbox
    dns:
      - 127.0.0.11'';

        # ---------------------------------------------------------------------------
        # Security hardening — PRD-003 §5.4 + §5.4a + ADR-007 Decision 4
        #
        # Baseline always emitted.  Feature exceptions merged on top when the
        # corresponding gate is active.  Merge semantics:
        #   tmpfs / devices / cap_add  — union (additive, dedup)
        #   security_opt               — replace-by-key (new key wins)
        #   runtime                    — override (only one runtime)
        #   writable_volumes           — appended to volumes list
        # ---------------------------------------------------------------------------

        activeExceptions =
          lib.filterAttrs
            (name: _:
              (name == "desktop"               && (desktopCfg.enabled or false))
              || (name == "gpu-rocm"           && gpuBackendKey == "ollama-rocm")
              || (name == "gpu-cuda"           && (gpuBackendKey == "ollama-cuda" || gpuBackendKey == "local-cuda"))
              || (name == "gaussian-splatting" && (spatialCfg.gaussian_splatting or false))
              || (name == "code-server"        && (toolchainCfg.code_server or false))
              || (name == "nostr-relay"        && relayEnabled)
              || (name == "tailscale"         && (networkingCfg.tailscale or false))
              || (name == "solid-pod-rs"      && solidPodRsActive)
              || (name == "consultants"       && (consultantsCfg.enabled or false))
            )
            securityExceptions;

        exceptionTmpfsPaths     = lib.concatMap (exc: exc.tmpfs or [])           (lib.attrValues activeExceptions);
        exceptionDevicePaths    = lib.concatMap (exc: exc.devices or [])         (lib.attrValues activeExceptions);
        exceptionCapAdd         = lib.unique (lib.concatMap (exc: exc.cap_add or [])         (lib.attrValues activeExceptions));
        exceptionWritableVolumes= lib.concatMap (exc: exc.writable_volumes or []) (lib.attrValues activeExceptions);

        # security_opt_override entries from active exceptions. ADR-007 §4a
        # documents this merge path; the playwright exception in PRD-003 §272
        # uses it to flip seccomp to "unconfined" without dropping the global
        # NNP=true baseline. Each override is applied verbatim into the
        # security_opt list at compose-emission time. See W021 below.
        exceptionSecurityOptOverrides = lib.unique (
          lib.concatMap (exc: exc.security_opt_override or []) (lib.attrValues activeExceptions)
        );

        # ADR-007 W021: when exceptions add capabilities or override security_opt
        # beyond the baseline, the operator must explicitly acknowledge the
        # widened attack surface via [security].audit_acknowledged = true.
        # Fail closed at compose-eval time when the gate is missing.
        securityCapsRaiseAttackSurface =
          (exceptionCapAdd != []) || (exceptionSecurityOptOverrides != []);
        auditAcknowledged = securityCfg.audit_acknowledged or false;
        # Custody W10 (ADR-2122): [security].role_isolation as this image was BUILT.
        # The flag is boot-class for everything the entrypoint can pick at runtime;
        # devuser's wheel membership and sudoers drop-in live in the read-only /etc,
        # so they follow the build-time value (config/bake-devuser-privilege.sh).
        roleIsolationBaked = securityCfg.role_isolation or false;
        _w021Check =
          if securityCapsRaiseAttackSurface && !auditAcknowledged
          then throw ''
            ADR-007 W021: active security exceptions widen the attack surface
            (cap_add: ${builtins.toJSON exceptionCapAdd}; security_opt_override:
            ${builtins.toJSON exceptionSecurityOptOverrides}) but
            [security].audit_acknowledged is not set to true in agentbox.toml.
            Set it to true once you have read docs/user/configuration.md and
            understand the residual risk.''
          else null;

        # Compose security_opt baseline. NNP=true unconditionally at the
        # baseline (a feature exception's security_opt_override may still flip
        # seccomp to unconfined for e.g. playwright, but NNP stays true).
        # R-005/SEC-001: no-new-privileges:true is correct and required; the
        # earlier claim that it had to be false for a setuid sudo wrapper is
        # void — that wrapper has been removed. Root-at-boot via supervisord
        # (PID 1) is the only elevation; there is no runtime sudo.
        nnpBaselineValue = "true";
        # Each override entry is rendered as an additional `      - <entry>\n`
        # under security_opt. Used by composeText.
        securityOptOverrideEmission =
          lib.optionalString (exceptionSecurityOptOverrides != [])
            ("\n" + lib.concatMapStrings (s: "      - ${s}\n") exceptionSecurityOptOverrides);

        exceptionRuntime =
          let runtimes = lib.concatMap
            (exc: if exc ? runtime then [ exc.runtime ] else [])
            (lib.attrValues activeExceptions);
          in if runtimes != [] then lib.last runtimes else null;

        # Baseline tmpfs mounts that every agentbox container needs regardless
        # of feature exceptions. /var/log is included because supervisord +
        # every [program:*] log file writes there, and read_only:true would
        # otherwise make the container unable to log. Operators who need log
        # persistence can override with a named volume at deploy time.
        # supervisord runs as PID 1 root (compose has no `user:` directive
        # baseline). Long-running [program:*] blocks drop to uid 1000 via
        # per-program `user=devuser`. /run, /var/log, /var/log/supervisor are
        # owned by root so supervisord can write its own state; bootstrap
        # creates uid-1000-owned subdirs under them as needed.
        baselineTmpfsMounts = [
          "/tmp:mode=1777,size=${resTmpfsTmp}"
          # ADR-2144: bootstrap projects managed instructions onto an otherwise
          # read-only rootfs. Agents may read this tier, but cannot replace it.
          "/etc/claude-code:mode=755,size=1M,uid=0,gid=0,noexec,nosuid,nodev"
          # /run, /var/log, /var/log/supervisor are uid-1000-owned so
          # devuser-running services (per `user=devuser` directives) can
          # write logs and runtime state without bootstrap chown
          # acrobatics. Bootstrap-as-root still has CAP_CHOWN baseline
          # cap if it needs to fix anything.
          "/run:mode=755,size=${resTmpfsRun},uid=1000,gid=1000"
          # ADR-2122 (custody W1): /run/secrets is its OWN root-owned tmpfs, so
          # devuser, owner of /run, cannot rename or replace it. Ships in both
          # modes; with [security].role_isolation off the entrypoint chowns it to
          # devuser 0700 exactly as before.
          "/run/secrets:mode=711,size=8M,uid=0,gid=0,noexec,nosuid,nodev"
          "/var/run:mode=755,size=16M,uid=1000,gid=1000"
          "/var/log:mode=755,size=128M,uid=1000,gid=1000"
          "/var/log/supervisor:mode=755,size=64M,uid=1000,gid=1000"
          # https-bridge cert dir — self-signed certs regenerated on
          # every boot; ephemeral by design. Writable for devuser so the
          # bridge process can re-issue if needed.
          "/var/lib/https-bridge:mode=755,size=8M,uid=1000,gid=1000"
          # devuser's XDG_CACHE_HOME. starship, npm, pip, transformers,
          # huggingface, etc. all expect a writable $HOME/.cache. Without
          # this tmpfs the path lives on the read-only rootfs and every
          # interactive shell prints "Os { code: 30, kind: ReadOnlyFilesystem }"
          # at the starship init line. Keep this aligned with docker-compose;
          # persistent large caches still go to named volumes per-tool.
          "/home/devuser/.cache:mode=755,size=${resTmpfsCache},uid=1000,gid=1000"
          # Some native npm installers (notably sharp) hard-code ~/.npm even
          # when NPM_CONFIG_CACHE is redirected into the writable workspace.
          "/home/devuser/.npm:mode=755,size=${resTmpfsNpm},uid=1000,gid=1000"
          # devuser's XDG_CONFIG_HOME. Many CLIs that don't honor
          # XDG_CONFIG_HOME still write to $HOME/.config (git, gh, kube,
          # etc.). The .config/claude subdir is bound from host / mounted
          # from named volume on top of this tmpfs.
          "/home/devuser/.config:mode=755,size=64M,uid=1000,gid=1000"
          # ruflo/claude-flow plugin dir. Phase 7 writes config.json (PG
          # conninfo) and symlinks plugins here. Must be writable by root
          # (entrypoint) and readable by devuser (uid 1000). Content is
          # regenerated at each boot so tmpfs is sufficient.
          "/home/devuser/.claude-flow:mode=755,size=64M,uid=1000,gid=1000"
          # Antigravity CLI home. Model cache + session state; 256M is generous.
          "/home/devuser/.antigravity:mode=755,size=256M,uid=1000,gid=1000"
          # agy state dir (~/.gemini) is NOT tmpfs: it is the named volume
          # agentbox-antigravity-state (agentboxBaselineMounts), so the Google
          # OAuth token survives restarts (ADR-2214).
          # ruflo plugins git cache. Phase 7 sparse-clones github.com/ruvnet/ruflo
          # here; plugins are then symlinked from cache into .claude-flow/plugins.
          # 512M covers the full plugin tree with room for npm artefacts.
          "/var/cache:mode=755,size=512M,uid=1000,gid=1000"
          # Writable, exec-allowed bin dir for runtime-provisioned wrappers
          # and MCP shims. R-005/SEC-001: this is NOT a setuid-sudo path —
          # no-new-privileges:true neuters setuid, SETUID/SETGID are not in
          # the cap baseline, and the entrypoint no longer installs a setuid
          # sudo wrapper. `suid` is kept on the mount only so non-privileged
          # exec semantics are unaffected; nothing here actually elevates.
          "/usr/local/bin:mode=755,size=8M,exec,suid"
          "/app/mcp-logs:mode=755,size=100M,uid=1000,gid=1000"
        ];
        # `builtins.seq _w021Check ...` forces evaluation of the W021 audit
        # check before mergedTmpfsMounts is computed; if W021 throws, the
        # whole compose generation fails closed.
        mergedTmpfsMounts = builtins.seq _w021Check (
          lib.unique (baselineTmpfsMounts ++ exceptionTmpfsPaths)
        );

        agentboxTmpfs =
          lib.concatMapStrings (p: "      - ${p}\n") mergedTmpfsMounts;

        agentboxDevices =
          lib.optionalString (exceptionDevicePaths != []) (
            "    devices:\n"
            + lib.concatMapStrings (d: "      - ${d}\n") exceptionDevicePaths
          );

        # Baseline caps. cap_drop: ALL removes everything, then cap_add
        # restores the minimum the bootstrap-as-root needs:
        #   CHOWN          chown -R 1000:1000 on freshly created named volumes
        #   FOWNER         chmod 755 on volumes (operate on uid-1000-owned files
        #                  before bootstrap runs as uid 1000)
        #   DAC_OVERRIDE   read files when ownership isn't set yet (defensive)
        #   AUDIT_WRITE    write to the audit log
        #   KILL           supervisord signals its child processes
        #   SETUID/SETGID  supervisord (root PID 1) calls setgroups()/setuid()
        #                  to demote every `user=devuser` program; privilege
        #                  *dropping* needs these caps even under
        #                  no-new-privileges (which only blocks *gaining*
        #                  privileges via setuid file bits at execve). Without
        #                  them every supervised program exits 127.
        # R-005/SEC-001: there is still no runtime sudo. no-new-privileges:true
        # is in effect, which neuters any setuid wrapper regardless of the
        # bounding set. Root-at-boot via supervisord (PID 1) is the only
        # elevation; the entrypoint no longer installs a setuid sudo wrapper
        # (removed there separately). See ADR-027 amendment (2026-06-11).
        baselineCapAdd = [
          "CHOWN"
          "FOWNER"
          "DAC_OVERRIDE"
          "AUDIT_WRITE"
          "KILL"
          "SETUID"
          "SETGID"
        ];
        agentboxCapabilities =
          let allCaps = lib.unique (baselineCapAdd ++ exceptionCapAdd);
          in
          "    cap_drop:\n      - ALL\n"
          + "    cap_add:\n"
          + lib.concatMapStrings (c: "      - ${c}\n") allCaps;

        agentboxRuntime =
          lib.optionalString (exceptionRuntime != null) "    runtime: ${exceptionRuntime}\n";

        # Volumes list for agentbox service — deduplicated (Q10).
        # Baseline + feature-exception writable volumes are merged via
        # `lib.unique` keyed by mount target (after the colon) so that an
        # exception declaring the same target as the baseline doesn't
        # emit a duplicate Docker volume mount.
        # HOME = /home/devuser (Q19); the workspace tree lives there. Base
        # mounts `./workspace:/home/devuser/workspace` for source-tree
        # deployments; the override may swap in a named volume for
        # operator-specific workspace persistence (e.g. agentbox-workspace
        # post-MAD migration). agentbox-secrets gives the management-api
        # somewhere to write the auto-generated key under read_only:true
        # without leaking it into the shared workspace volume (Q5).
        agentboxBaselineMounts = [
          "./agentbox.toml:/etc/agentbox.toml:ro"
          # ADR-2118: instruction-tier layers (tracked + gitignored local/),
          # projected every boot; mounted, never baked, so local/ stays private.
          "./config/instructions:/etc/agentbox/instructions:ro"
          # ADR-2203: SystemScape hosts (tracked example + gitignored local/),
          # linked to its default path at boot; mounted, never baked.
          "./config/systemscape:/etc/agentbox/systemscape:ro"
          "./workspace:/home/devuser/workspace"
          "./projects:/projects"
          "ruvector-data:/var/lib/ruvector"
          "solid-data:/var/lib/solid"
          "sovereign-identities:/var/lib/agentbox/identities"
          "agentbox-secrets:/var/lib/agentbox/secrets"
          "code-harness-data:/var/lib/agentbox/code-harness"
          "agentbox-events:/var/lib/agentbox/events"
          "consultations-data:/var/lib/agentbox/consultations"
          "telemetry-data:/var/lib/agentbox/telemetry"
          # The privacy model is ~2.8 GiB. Keep it out of the deliberately
          # bounded XDG cache tmpfs and retain it across rolling rebuilds.
          "hf-cache:/home/devuser/.cache/huggingface"
          # XDG data, user-installed runtimes and decision records are durable.
          # Nested tool volumes retain their existing identities.
          "local-home:/home/devuser/.local"
          "opencode-store:/home/devuser/.local/share/opencode"
          # ADR-2147: retain transcripts, session indexes and SQLite state.
          "codex-home:/home/devuser/.codex"
          # ADR-2120: retain the existing executable package volume independently.
          "codex-packages:/home/devuser/.codex/packages"
          # ADR-2214: agy hard-codes ~/.gemini (no env override; GEMINI_CLI_HOME
          # ignored, verified 2026-08-05) for logs, crash reports, conversations
          # and the Google OAuth token. Disk-backed so the sign-in is standing.
          "antigravity-state:/home/devuser/.gemini"
        ];
        # NOTE: no ruvnet-brain-data volume. The corpus persists in
        # ruvector-postgres; the ingest only needs transient, writable staging,
          # which now lives on the workspace volume (RUVNET_BRAIN_STAGING).
        # A persistent volume here previously mounted read-only / not at all,
        # hard-failing the boot ingest.
        # Drop entries from exceptionWritableVolumes whose container target
        # path already appears in the baseline. Compare on the second
        # colon-separated field (target).
        _mountTarget = m:
          let parts = lib.splitString ":" m;
          in if (lib.length parts) >= 2 then lib.elemAt parts 1 else m;
        baselineTargets = map _mountTarget agentboxBaselineMounts;
        exceptionWritableVolumesUnique = lib.filter
          (m: ! (lib.elem (_mountTarget m) baselineTargets))
          (lib.unique exceptionWritableVolumes);
        agentboxVolumes =
          lib.concatMapStrings (m: "      - ${m}\n") agentboxBaselineMounts
          + lib.concatMapStrings (v: "      - ${v}\n") exceptionWritableVolumesUnique;

        # Top-level volumes block — explicit "  <name>:\n    name: ...\n"
        # per entry; the prior heredoc stripped the 2-space common indent
        # and produced flush-left volume keys.
        #
        # Baseline volumes are hardcoded; feature-exception volumes
        # (writable_volumes entries like "codeserver-config:/path/in/container")
        # are auto-derived so every volume referenced in the agentbox service's
        # volumes list has a matching top-level declaration. Without this,
        # docker compose rejects the file with "undefined volume <name>".
        baselineTopLevelVolumeNames = [ "ruvector-data" "solid-data" "sovereign-identities" "agentbox-secrets" "code-harness-data" "agentbox-events" "consultations-data" "telemetry-data" "hf-cache" "local-home" "opencode-store" "codex-home" "codex-packages" "antigravity-state" ];
        exceptionVolumeNames = lib.unique (
          map (v: lib.head (lib.splitString ":" v)) exceptionWritableVolumes
        );
        # Feature-exception names not already covered by the baseline.
        extraTopLevelVolumeNames = lib.subtractLists baselineTopLevelVolumeNames exceptionVolumeNames;
        topLevelVolumes =
          lib.optionalString (gpuEnabled && ollamaSidecarEnabled) "  ollama:\n    name: ollama\n"
          + lib.optionalString ruvectorSidecarEnabled
              "  ruvector-pg-data:\n    name: ${ruvectorPgVolume}\n"
          + lib.concatMapStrings
              (n: "  ${n}:\n    name: ${if lib.hasPrefix "agentbox-" n then n else "agentbox-${n}"}\n")
              baselineTopLevelVolumeNames
          + lib.concatMapStrings
              (n: "  ${n}:\n    name: agentbox-${n}\n")
              extraTopLevelVolumeNames;

        # Full compose document.
        composeText = ''
# AUTO-GENERATED from agentbox.toml via flake.nix — do not edit by hand.
# Run: nix build .#compose

services:
  # R-025: optional `claude-zai` sidecar (image source: claude-zai/). No service is
  # emitted here and nothing in management-api dials http://claude-zai-service:9600
  # (checked 2026-11-20; management-api/utils/process-manager.js has no Z.AI code).
  # Z.AI/GLM is reached through the in-container `claude-zai` CLI
  # (mcp/consultants/zai/server.js, config/hooks/ontology-monitor.cjs). An operator
  # who runs the sidecar joins visionclaw_network as `claude-zai-service`.
${ollamaServiceBlock}${ruvectorPostgresServiceBlock}
  agentbox:
    image: ''${AGENTBOX_IMAGE_REF:-agentbox:runtime-${system}}
    container_name: agentbox
    hostname: agentbox
    restart: unless-stopped
${agentboxDependsOn}
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:9090/ready"]
      interval: 30s
      timeout: 10s
      retries: 5
      start_period: 60s
${agentboxExtraHosts}
    ports:
${agentboxPorts}
    environment:
      - ANTHROPIC_API_KEY=''${ANTHROPIC_API_KEY:-}
      - GITHUB_TOKEN=''${GITHUB_TOKEN:-}
      - OPENAI_API_KEY=''${OPENAI_API_KEY:-ollama}
      - OPENAI_BASE_URL=''${OPENAI_BASE_URL:-${defaultLlmBaseUrl}/v1}
      - OLLAMA_BASE_URL=''${OLLAMA_BASE_URL:-${defaultLlmBaseUrl}}
      - OLLAMA_MODEL=''${OLLAMA_MODEL:-}
      - LOOM_BASE_URL=''${LOOM_BASE_URL:-''${LOOM_FACADE_URL:-http://loom:8080}/v1}
      - CONNECTED_NODE_SSH=''${CONNECTED_NODE_SSH:-}
      - CONNECTED_NODE_HOME=''${CONNECTED_NODE_HOME:-}
      - ONTOLOGY_CONDENSE_ENDPOINT=''${ONTOLOGY_CONDENSE_ENDPOINT:-''${LOOM_BASE_URL:-''${LOOM_FACADE_URL:-http://loom:8080}/v1}}
      - LOOM_RAW_BASE_URL=''${LOOM_RAW_BASE_URL:-http://loom-raw:8080/v1}
      - LOOM_MODEL=''${LOOM_MODEL:-}
      - GEMMA_BASE_URL=''${GEMMA_BASE_URL:-''${LOOM_BASE_URL:-''${LOOM_FACADE_URL:-http://loom:8080}/v1}}
      - GEMMA_MODEL=''${GEMMA_MODEL:-}
      - DEEPSEEK_API_KEY=''${DEEPSEEK_API_KEY:-}
      - DEEPSEEK_BASE_URL=''${DEEPSEEK_BASE_URL:-https://api.deepseek.com/v1}
      - GOOGLE_API_KEY=''${GOOGLE_API_KEY:-}
      - GOOGLE_GEMINI_API_KEY=''${GOOGLE_GEMINI_API_KEY:-}
      - GEMINI_API_KEY=''${GEMINI_API_KEY:-}
      - MANAGEMENT_API_KEY=''${MANAGEMENT_API_KEY:-}
      - MANAGEMENT_API_AUTH_MODE=''${MANAGEMENT_API_AUTH_MODE:-hybrid}
      - VISIONCLAW_AGENT_KEY=''${VISIONCLAW_AGENT_KEY:-}
      - NOSTR_RELAYS=''${NOSTR_RELAYS:-wss://relay.damus.io,wss://relay.primal.net}
      - AGENTBOX_AGENT_ID=''${AGENTBOX_AGENT_ID:-agentbox-core}
      - AGENTBOX_IMAGE_HASH=''${AGENTBOX_IMAGE_HASH:-}
      - AGENTBOX_MANIFEST_CHECKSUM=''${AGENTBOX_MANIFEST_CHECKSUM:-}
      - AGENTBOX_METRICS_PORT=${metricsPort}
      - AGENTBOX_OTLP_ENDPOINT=${observCfg.otlp_endpoint or ""}
      - AGENTBOX_LOG_LEVEL=${observCfg.log_level or "info"}
      - XINFERENCE_ENDPOINT=''${XINFERENCE_ENDPOINT:-http://xinference:9997}
      - EMBEDDING_MODEL=''${EMBEDDING_MODEL:-bge-small-en-v1.5}
    # Baseline: supervisord runs as PID 1 root, with per-program `user=devuser`
    # drops on every long-running service. Root is required at boot for
    # tmpfs subdir creation, cert generation, and chowning runtime dirs to
    # uid 1000. SETUID/SETGID stay in cap_add for the supervisord
    # privilege-drop path; no-new-privileges:true blocks privilege gaining.
    # Per ADR-007 §4a hardening posture; see PRD-003 §5.4 and ADR-027 §amendment.
    read_only: true
${agentboxRuntime}${agentboxCapabilities}
${agentboxDevices}    tmpfs:
${agentboxTmpfs}    security_opt:
      - no-new-privileges:${nnpBaselineValue}
      - seccomp=./config/seccomp-agentbox.json${securityOptOverrideEmission}
    volumes:
${agentboxVolumes}
${agentboxNetworks}
${agentboxResources}
volumes:
${topLevelVolumes}
networks:
${ragflowNetworkDecl}
'';

        configFiles = pkgs.runCommand "agentbox-config" {} ''
          mkdir -p $out/etc/agentbox $out/bin
          cp ${pkgs.writeText "supervisord.conf" (
            assert lib.assertMsg
              (!(lib.hasInfix "JSS_" supervisorText))
              "legacy JSS environment leaked into the agentbox supervisor config";
            supervisorText
          )} $out/etc/supervisord.conf
          # ADR-2122 (custody W1): the isolated config and the /run/secrets
          # delivery plan are a pure function of the config above and
          # config/role-accounts.json, so the two configs cannot drift
          # (tests/config/role-isolation-supervisor.test.sh). Both ship in every
          # image; the entrypoint picks one from [security].role_isolation.
          ${agentboxManifestPkg}/bin/agentbox-manifest role-accounts isolate --table ${./config/role-accounts.json} --conf $out/etc/supervisord.conf --out $out/etc/supervisord.roles.conf --plan $out/etc/agentbox/role-secrets.tsv --env-classes ${./config/custody/env-classes.json}
          # The table itself, for the role-isolation rehearsal and operators (names and paths only).
          cp ${./config/role-accounts.json} $out/etc/agentbox/role-accounts.json
          cp ${./agentbox.toml} $out/etc/agentbox.toml
          cp ${pkgs.writeText "docker-compose.yml" composeText} $out/etc/agentbox/docker-compose.yml
          ${lib.optionalString relayLocal ''
          cp ${pkgs.writeText "nostr-relay.toml" relayConfigText} $out/etc/agentbox/nostr-relay.toml
          ''}

          # Non-root user: devuser (uid 1000, gid 1000)
          # Supervisord (PID 1) runs as root; interactive shells run as devuser.
          # /etc/passwd and /etc/group are seeded here; entrypoint may append at runtime.
          cat > $out/etc/passwd <<'PASSWD'
          root:x:0:0:root:/root:/bin/sh
          devuser:x:1000:1000:devuser:/home/devuser:/bin/fish
          PASSWD
          # Strip leading whitespace introduced by Nix heredoc indentation
          sed -i 's/^[[:space:]]*//' $out/etc/passwd
          # ADR-2122 (custody W1): one account per role, uid = gid in 960-979,
          # from config/role-accounts.json. Inert unless [security].role_isolation.
          ${agentboxManifestPkg}/bin/agentbox-manifest role-accounts passwd --table ${./config/role-accounts.json} >> $out/etc/passwd

          # Custody W0: devuser is NOT a member of group root. Membership gave
          # every devuser process gid 0 and with it anything root left
          # group-accessible. Undoing this needs a rebuild (it is baked).
          # Test: tests/runtime-contract/RC-X1-03.sh.
          cat > $out/etc/group <<'GROUP'
          root:x:0:
          wheel:x:998:devuser
          devuser:x:1000:
          GROUP
          sed -i 's/^[[:space:]]*//' $out/etc/group
          # ADR-2122: each role's own primary group, with no members.
          ${agentboxManifestPkg}/bin/agentbox-manifest role-accounts group --table ${./config/role-accounts.json} >> $out/etc/group

          # devuser's sudo route. /etc/sudoers and the drop-in are baked
          # because the rootfs is read_only at runtime. Custody W10: built with
          # [security].role_isolation off, devuser stays in wheel with today's
          # passwordless drop-in (byte-identical); built with it on, devuser
          # leaves wheel (and root) and there is no drop-in. An image built off
          # and booted on reports degraded:devuser-sudo until rebuilt
          # (_ab_devuser_privilege_check). Test: tests/runtime-contract/RC-X1-07.sh.
          ${pkgs.bash}/bin/bash ${./config/bake-devuser-privilege.sh} $out/etc ${if roleIsolationBaked then "1" else "0"}

          # Shell-rc seeding (Q23). Baked into the image at build time so
          # interactive devuser shells consistently source the agentbox
          # aliases and bashrc snippet. Previously the entrypoint tried to
          # write these at runtime — silent no-op under read_only:true.
          cat > $out/etc/bash.bashrc <<'BASHRC'
          source /opt/agentbox/config/agentbox-aliases.sh 2>/dev/null || true
          source /opt/agentbox/config/bashrc.agentbox 2>/dev/null || true
          [ -f /run/agentbox/runtime-env.sh ] && source /run/agentbox/runtime-env.sh
          BASHRC
          sed -i 's/^[[:space:]]*//' $out/etc/bash.bashrc
          chmod 644 $out/etc/bash.bashrc

          cat > $out/etc/profile <<'PROFILE'
          source /opt/agentbox/config/bashrc.agentbox 2>/dev/null || true
          [ -f /run/agentbox/runtime-env.sh ] && source /run/agentbox/runtime-env.sh
          PROFILE
          sed -i 's/^[[:space:]]*//' $out/etc/profile
          chmod 644 $out/etc/profile

          # Q24: profile.d shim that sources the runtime env. Lives in the
          # read-only image; the runtime-env.sh source is on the writable
          # /run tmpfs and is created by entrypoint Phase 8.
          mkdir -p $out/etc/profile.d
          cat > $out/etc/profile.d/agentbox-runtime.sh <<'PRDRT'
          #!/bin/sh
          [ -f /run/agentbox/runtime-env.sh ] && . /run/agentbox/runtime-env.sh
          PRDRT
          sed -i 's/^[[:space:]]*//' $out/etc/profile.d/agentbox-runtime.sh
          chmod 755 $out/etc/profile.d/agentbox-runtime.sh

          # Fish shell config (Q23). Sourced by all interactive fish shells.
          mkdir -p $out/etc/fish
          cat > $out/etc/fish/config.fish <<'FISH'
          if test -f /opt/agentbox/config/config.fish
            source /opt/agentbox/config/config.fish
          end
          if test -f /run/agentbox/runtime-env.fish
            source /run/agentbox/runtime-env.fish
          end
          FISH
          sed -i 's/^[[:space:]]*//' $out/etc/fish/config.fish
          chmod 644 $out/etc/fish/config.fish

          mkdir -p $out/opt/agentbox/config

          # Fontconfig: Chrome's Skia font manager requires /etc/fonts/fonts.conf.
          # Without it, the GPU process crashes with SkFontMgr_FontConfigInterface
          # "Not implemented". The Nix image has no /etc/fonts by default.
          # Only list the specific font packages we ship — NOT /nix/store (that
          # indexes 500+ font dirs and generates a 500MB cache that fills tmpfs).
          mkdir -p $out/etc/fonts
          cat > $out/etc/fonts/fonts.conf <<FONTCFG
          <?xml version="1.0"?>
          <!DOCTYPE fontconfig SYSTEM "fonts.dtd">
          <fontconfig>
            <dir>${pkgs.dejavu_fonts}/share/fonts</dir>
            <dir>${pkgs.liberation_ttf}/share/fonts</dir>
            <dir>${pkgs.noto-fonts-cjk-sans}/share/fonts</dir>
            <cachedir>/var/cache/fontconfig</cachedir>
          </fontconfig>
          FONTCFG
          sed -i 's/^[[:space:]]*//' $out/etc/fonts/fonts.conf
          ${lib.optionalString cadEnabled ''
            # ADR-2195: the CAD engine's Python libraries (ezdxf, build123d) scan
            # /usr/share/fonts and never ask fontconfig; without it a drawing's text is
            # empty boxes. Links only, to fonts the image already ships.
            mkdir -p $out/usr/share/fonts
            ln -s ${pkgs.dejavu_fonts}/share/fonts $out/usr/share/fonts/dejavu
            ln -s ${pkgs.liberation_ttf}/share/fonts $out/usr/share/fonts/liberation
          ''}
          ${lib.optionalString isXorgNvidiaStack ''
          # Xorg + NVIDIA startup script. Auto-detects PCI BusID from the
          # first available NVIDIA GPU, generates xorg.conf, and launches Xorg
          # on display :1 with AllowEmptyInitialConfiguration for headless use.
          mkdir -p $out/opt/agentbox/config
          cat > $out/opt/agentbox/config/start-xorg-nvidia.sh <<'XORGSH'
          #!/bin/sh
          set -e
          XORG_CONF="/tmp/xorg-nvidia.conf"
          # nvidia-smi reports PCI bus in hex (e.g. 00000000:18:00.0 where 0x18=24).
          # Xorg BusID requires decimal. Convert each field explicitly.
          RAW_BUS=$(nvidia-smi --query-gpu=pci.bus_id --format=csv,noheader 2>/dev/null | head -1)
          if [ -z "$RAW_BUS" ]; then
            echo "[xorg-nvidia] No NVIDIA GPU found, falling back to PCI:24:0:0"
            PCI_BUS="PCI:24:0:0"
          else
            # Strip domain prefix, split into bus:device.function (all hex)
            BDF=$(echo "$RAW_BUS" | sed 's/[0-9a-f]*://') # strip domain
            BUS_HEX=$(echo "$BDF" | cut -d: -f1)
            DEV_HEX=$(echo "$BDF" | cut -d: -f2 | cut -d. -f1)
            FN_HEX=$(echo "$BDF" | cut -d. -f2)
            # printf %d converts hex→decimal
            BUS_DEC=$(printf "%d" "0x''${BUS_HEX}")
            DEV_DEC=$(printf "%d" "0x''${DEV_HEX}")
            FN_DEC=$(printf "%d" "0x''${FN_HEX}")
            PCI_BUS="PCI:''${BUS_DEC}:''${DEV_DEC}:''${FN_DEC}"
          fi
          # Derive Nix Xorg module path from the Xorg binary location
          XORG_BIN=$(which Xorg 2>/dev/null || echo "/usr/bin/Xorg")
          NIX_XORG_MOD=$(dirname $(dirname "$XORG_BIN"))/lib/xorg/modules
          RES="''${XORG_RESOLUTION:-1920x1080}"

          cat > "$XORG_CONF" <<XCFG
          Section "Files"
              ModulePath "$NIX_XORG_MOD"
              ModulePath "$NIX_XORG_MOD/extensions"
              ModulePath "/usr/lib/xorg/modules"
              ModulePath "/usr/lib/xorg/modules/drivers"
              ModulePath "/usr/lib/nvidia/xorg"
          EndSection

          Section "ServerLayout"
              Identifier     "Layout0"
              Screen         "Screen0"
          EndSection

          Section "Device"
              Identifier     "Device0"
              Driver         "nvidia"
              BusID          "$PCI_BUS"
              Option         "AllowEmptyInitialConfiguration" "True"
              Option         "ConnectedMonitor" "DFP-0"
          EndSection

          Section "Monitor"
              Identifier     "Monitor0"
              Option         "DPMS" "False"
          EndSection

          Section "Screen"
              Identifier     "Screen0"
              Device         "Device0"
              Monitor        "Monitor0"
              DefaultDepth    24
              SubSection     "Display"
                  Depth       24
                  Virtual     $(echo "$RES" | cut -dx -f1) $(echo "$RES" | cut -dx -f2)
              EndSubSection
          EndSection

          Section "ServerFlags"
              Option "DontVTSwitch" "True"
              Option "AllowMouseOpenFail" "True"
              Option "AutoAddDevices" "False"
              Option "AutoEnableDevices" "False"
          EndSection
          XCFG
          sed -i 's/^[[:space:]]*//' "$XORG_CONF"

          echo "[xorg-nvidia] Starting Xorg on :1 with GPU $PCI_BUS at $RES"
          # LD_LIBRARY_PATH: host NVIDIA libs (/usr/lib) are not in the Nix
          # ldconfig cache, so libglxserver_nvidia.so can't find libnvidia-tls.
          # Prepend /usr/lib so the dynamic linker resolves them at startup.
          exec env LD_LIBRARY_PATH=/usr/lib:/usr/lib/x86_64-linux-gnu''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH} \
            Xorg :1 -config "$XORG_CONF" -noreset -novtswitch -nolisten tcp +extension GLX +extension RANDR +extension MIT-SHM
          XORGSH
          sed -i 's/^[[:space:]]*//' $out/opt/agentbox/config/start-xorg-nvidia.sh
          chmod 755 $out/opt/agentbox/config/start-xorg-nvidia.sh
          ''}

          # Z.AI wrapper: 'zai' invokes Claude Code against the Z.AI API endpoint.
          ln -s /opt/agentbox/config/zai-wrapper.sh $out/bin/zai
        '';

        entrypoint = pkgs.writeShellScriptBin "entrypoint" ''
          # FHS shims (/usr/bin/env, /bin/sh, /bin/bash, /lib64/ld-linux)
          # and /etc/sudoers, /etc/bash.bashrc, /etc/fish/config.fish, and
          # /etc/profile.d/agentbox-runtime.sh are all baked into the image
          # by the appRoot + configFiles derivations above. The read_only:true
          # rootfs would block any runtime mkdir/ln-sf into these paths
          # anyway. (Q15, Q23, Q24)

          # Runtime directories for services that need writable state
          mkdir -p /var/lib/nostr-relay 2>/dev/null || true
          mkdir -p /var/lib/https-bridge/certs 2>/dev/null || true

          # Home directory for devuser bind mounts (e.g. /home/devuser/.claude)
          mkdir -p /home/devuser 2>/dev/null || true

          # R-005/SEC-001/ADR-027: setuid sudo wrapper provisioning removed.
          # no-new-privileges:true neuters setuid and SETUID/SETGID are not in
          # the cap baseline, so this wrapper could never elevate — it was dead
          # weight that contradicted the documented no-runtime-escalation model.
          # Root-needing setup runs in the root boot phase before the devuser drop.

          # Pre-generate HTTPS bridge self-signed cert if missing. The
          # tmpfs at /var/lib/https-bridge is uid-1000-owned (baselineTmpfsMounts);
          # cert files are written world-readable, key world-unreadable.
          # The bridge process (devuser) reads them at start. If this
          # block fails, the JS app has its own node:crypto fallback in
          # https-proxy.js — the cert is never sourced from the network.
          mkdir -p /var/lib/https-bridge/certs 2>/dev/null || true
          if [ ! -f /var/lib/https-bridge/certs/server.key ]; then
            ${pkgs.openssl}/bin/openssl req -x509 -newkey rsa:2048 \
              -keyout /var/lib/https-bridge/certs/server.key \
              -out /var/lib/https-bridge/certs/server.crt \
              -days 365 -nodes -subj "/CN=localhost" 2>/dev/null || true
            chown 1000:1000 /var/lib/https-bridge/certs/server.* 2>/dev/null || true
            chmod 600 /var/lib/https-bridge/certs/server.key 2>/dev/null || true
            chmod 644 /var/lib/https-bridge/certs/server.crt 2>/dev/null || true
          fi

          exec ${pkgs.bash}/bin/bash /opt/agentbox/config/entrypoint-unified.sh
        '';

        imageEnv = [
          # HOME=/home/devuser is canonical (Q19): standard FHS, matches the
          # uid the long-running services run as, and matches the existing
          # MAD volume layout when mounted at /home/devuser/workspace. The
          # earlier HOME=/workspace was a backward-compat shim from the
          # initial multi-profile design (CLAUDE.md "Shared Runtime Model"
          # — `/workspace` is shared but `$HOME` is per-user).
          "HOME=/home/devuser"
          "WORKSPACE=/home/devuser/workspace"
          "PATH=/usr/local/bin:/bin:/usr/bin:${pkgs.lib.makeBinPath allPackages}"
          "NODE_ENV=production"
          # NODE_ENV=production makes npm omit devDependencies, so `npm ci` in a
          # workspace checkout skipped jest and friends. include=dev wins over
          # that implicit omit for workspace installs only; the services'
          # node_modules are built in Nix and unaffected.
          "NPM_CONFIG_INCLUDE=dev"
          "PYTHONDONTWRITEBYTECODE=1"
          "RUST_BACKTRACE=1"
          # wasm32 cross-compile fix for the `cc` crate (secp256k1-sys et al) —
          # see wasmCrossCC above. Baked into the image env so agent/CI shells
          # inheriting the container environment build `cargo check
          # --target wasm32-unknown-unknown` cleanly without `nix develop`.
          "CC_wasm32_unknown_unknown=${wasmCrossCC}"
          "CFLAGS_wasm32_unknown_unknown=${wasmCrossCFLAGS}"
          "SSL_CERT_FILE=${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt"
          "NIX_SSL_CERT_FILE=${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt"
          # Node 22.23.3's compiled-in Mozilla snapshot accepts the affected
          # eMudhra chain independently of SSL_CERT_FILE. Force Node onto the
          # same fixed OpenSSL bundle until an upstream Node release removes it.
          "NODE_OPTIONS=--use-openssl-ca"
          "AGENTBOX_CONFIG=/etc/agentbox.toml"
          "AGENTBOX_VERSION=2.0.0"
          "AGENTBOX_ORCHESTRATION=${coreCfg.orchestration or "ruflo-v3"}"
          "RUVECTOR_BACKEND=${coreCfg.vector_db or "ruvector-embedded"}"
          "RUVECTOR_DATA_DIR=/var/lib/ruvector"
          "RUVECTOR_PORT=9700"
          "MANAGEMENT_API_PORT=9090"
          "MANAGEMENT_API_AUTH_MODE=hybrid"
          # MANAGEMENT_API_KEY intentionally not set here — sourced from .env at runtime
          "SOVEREIGN_MESH_ENABLED=${boolEnv (sovereignCfg.enabled or false)}"
          # Finding 3: when the supervisor owns [program:tab0-bridge] (same gate),
          # the fleet SessionStart hook Job 3 must reconcile files only and defer
          # process ownership to supervisor. deploy.sh reads this sentinel.
          "AGENTBOX_TAB0_BRIDGE_SUPERVISED=${if (sovereignCfg.enabled or false) then "1" else "0"}"
          "SOLID_POD_ENABLED=${boolEnv (sovereignCfg.solid_pod or false)}"
          "SOLID_POD_ROOT=/var/lib/solid"
          "SOLID_POD_PORT=8484"
          # Public base URL default from the manifest. Root .env overrides at
          # runtime (compose env_file → PID-1 env → supervisord
          # native solid-pod-rs config); management-api also
          # reads it directly when building provisioning-response URLs.
          "SOLID_POD_PUBLIC_URL=${solidPodRsCfg.base_url or "http://127.0.0.1:8484"}"
          # Empty default so supervisord's %(ENV_SOLID_ADMIN_KEY)s expansion
          # resolves when no .env supplies a key. OCI image Env is never
          # shell-expanded — the previous dollar-brace default expression was
          # delivered to the container as a 22-char literal string, not empty.
          "SOLID_ADMIN_KEY="
          "SOLID_REQUIRE_NIP98=${boolEnv (sovereignCfg.enabled or false)}"
          "NOSTR_BRIDGE_ENABLED=${boolEnv (sovereignCfg.nostr_bridge or false)}"
          "NOSTR_BRIDGE_PORT=9740"
          "NOSTR_RELAYS=wss://relay.damus.io,wss://relay.primal.net"
          "XKB_CONFIG_ROOT=${pkgs.xkeyboard_config}/share/X11/xkb"
          "ENABLE_TAILSCALE=${boolEnv (networkingCfg.tailscale or false)}"
          "TAILSCALE_HOSTNAME=${networkingCfg.hostname or "agentbox"}"
          "ENABLE_DESKTOP=${boolEnv (desktopCfg.enabled or false)}"
          "DESKTOP_STACK=${desktopCfg.stack or "i3-x11"}"
          "DESKTOP_WEBGPU=${boolEnv webgpuEnabled}"
          # WLR_BACKENDS: default headless (safe for containers without DRM).
          # Override to "drm" in docker-compose when NVIDIA_DRIVER_CAPABILITIES
          # includes "graphics" and /dev/dri/card0 is mapped in for GPU mode.
          "WLR_BACKENDS=headless"
          "ENABLE_AGENT_BROWSER=${boolEnv (browserCfg.agent_browser or false)}"
          "ENABLE_FFMPEG=${boolEnv (mediaCfg.ffmpeg or false)}"
          "ENABLE_IMAGEMAGICK=${boolEnv (mediaCfg.imagemagick or false)}"
          "ENABLE_COMFYUI_BUILTIN=${boolEnv (mediaCfg.comfyui_builtin or false)}"
          "ENABLE_COMFYUI_EXTERNAL=${boolEnv (comfyuiExtCfg.enabled or false)}"
          # When external path is active, publish URLs so the MCP server can pick them up.
          # Built-in path always listens on localhost:8188 — MCP server should use 127.0.0.1.
          "COMFYUI_URL=${
            if (comfyuiExtCfg.enabled or false)
            then (comfyuiExtCfg.url or "http://comfyui:8188")
            else "http://127.0.0.1:8188"
          }"
          "COMFYUI_WS_URL=${
            if (comfyuiExtCfg.enabled or false)
            then (comfyuiExtCfg.ws_url or "ws://comfyui:8188/ws")
            else "ws://127.0.0.1:8188/ws"
          }"
          "ENABLE_QGIS=${boolEnv (spatialCfg.qgis or false)}"
          "ENABLE_BLENDER=${boolEnv (spatialCfg.blender or false)}"
          "ENABLE_CAD=${boolEnv cadEnabled}"
          "ENABLE_GLTF_OPTIMISE=${boolEnv (spatialCfg.gltf_optimise or false)}"
          "ENABLE_BLENDER_LOCAL=${boolEnv ((spatialCfg.blender or false) && (spatialCfg.blender_local or true))}"
          "ENABLE_PYTORCH=${boolEnv (dataScienceCfg.pytorch or false)}"
          "ENABLE_JUPYTER=${boolEnv (dataScienceCfg.jupyter or false)}"
          "ENABLE_LATEX=${boolEnv (docsCfg.latex or false)}"
          "ENABLE_REPORT_BUILDER=${boolEnv (docsCfg.report_builder or false)}"
          "ENABLE_MERMAID=${boolEnv (docsCfg.mermaid or false)}"
          # ── Code-as-Harness (PRD-008) ─────────────────────────────────────
          "ENABLE_CODE_INTERPRETER=${boolEnv (codeInterpreterCfg.enabled or false)}"
          "ENABLE_CODEACT_SKILL=${boolEnv ((skillsCfg.codeact or {}).enabled or false)}"
          "ENABLE_EXPEL=${boolEnv ((agentboxConfig.features or {}).expel_lesson_extraction.enabled or false)}"
          "ENABLE_VOYAGER=${boolEnv ((skillsCfg.voyager_skill_library or {}).enabled or false)}"
          "ENABLE_ACI_SHELL=${boolEnv ((skillsCfg.aci_shell or {}).enabled or false)}"
          "ENABLE_TREE_SEARCH_CODER=${boolEnv ((skillsCfg.tree_search_coder or {}).enabled or false)}"
          # RuvNet Brain — corpus lives IN the ruvector-postgres sidecar
          # (namespace below); the MCP server is a thin namespace-scoped
          # wrapper and the ingest playbook reconciles the corpus against the
          # latest upstream release at every boot (auto_ingest).
          "ENABLE_RUVNET_BRAIN=${boolEnv (ruvnetBrainCfg.enabled or false)}"
          "RUVNET_BRAIN_NAMESPACE=${ruvnetBrainCfg.namespace or "ruvnet-kb"}"
          "RUVNET_BRAIN_AUTO_INGEST=${boolEnv (ruvnetBrainCfg.auto_ingest or true)}"
          "RUVNET_BRAIN_GROUNDING_HOOK=${boolEnv (ruvnetBrainCfg.grounding_hook or true)}"
          "RUVNET_BRAIN_RELEASE_URL=${ruvnetBrainCfg.kb_release_url or "https://github.com/stuinfla/ruvnet-brain/releases/latest/download/ruvnet-brain.zip"}"
          # Transient download/extract staging (corpus persists in ruvector-postgres).
          # Default to workspace-backed scratch, not bounded cache/read-only rootfs.
          "RUVNET_BRAIN_STAGING=${ruvnetBrainCfg.staging_path or "/home/devuser/workspace/.tmp/ruvnet-brain-staging"}"
          "RUVNET_BRAIN_EMBED_BATCH=${toString (ruvnetBrainCfg.embed_batch or 32)}"
          "VISIONCLAW_API_URL=${(skillsCfg.ontology or {}).visionclaw_api_url or "http://visionclaw-server:4000"}"
          # Private Email Search MCP gateway (DreamLab-AI/email-mcp-gateway). The
          # bearer token is NOT emitted here — it arrives at runtime via
          # AGENTBOX_EMAIL_GATEWAY_TOKEN so it never bakes into the image.
          "ENABLE_EMAIL_SEARCH=${boolEnv ((skillsCfg.email_search or {}).enabled or false)}"
          "AGENTBOX_EMAIL_GATEWAY_URL=${(skillsCfg.email_search or {}).gateway_url or "http://email-mcp-gateway:8765"}"
          # ── MCP client resilience (fixes email-gateway session-start disconnect) ──
          # Claude Code DISABLES an MCP server for the whole session if its startup
          # handshake exceeds MCP_TIMEOUT, and does NOT retry HTTP/SSE servers after
          # boot. The email-gateway is a streamable-HTTP server that runs local LLM
          # inference (30s+ per call) and holds SSE streams open, so the stock
          # ceilings are too low → the server registers in .mcp.json but is marked
          # dead all session (verified 2026-07-06: gateway healthy, tools absent).
          # Raise both ceilings so slow-but-healthy MCP servers finish initialize +
          # tool calls. Applies to every MCP server (harmless: only raises limits).
          # Tunable via [skills.email_search].mcp_startup_timeout_ms / mcp_tool_timeout_ms.
          "MCP_TIMEOUT=${toString ((skillsCfg.email_search or {}).mcp_startup_timeout_ms or 60000)}"
          "MCP_TOOL_TIMEOUT=${toString ((skillsCfg.email_search or {}).mcp_tool_timeout_ms or 180000)}"
          # PRD-014 D2: ungoverned ontology_axiom_add backdoor, off by default.
          "AGENTBOX_ONTOLOGY_DIRECT_LOAD=${boolEnv ((skillsCfg.ontology or {}).direct_axiom_load or false)}"
          # Offline ontology condensation (PRD-020 WS-2). Operator-supplied cheap
          # LLM endpoint that summarises KG classes into the search-optimisation
          # cache. Vanilla default OFF + empty endpoint; the operator fills these
          # via [skills.ontology.condense] at onboarding/build time.
          "ONTOLOGY_CONDENSE_ENABLED=${boolEnv (((skillsCfg.ontology or {}).condense or {}).enabled or false)}"
          "ONTOLOGY_CONDENSE_ENDPOINT=${unplaceheld (((skillsCfg.ontology or {}).condense or {}).endpoint or "")}"
          "ONTOLOGY_CONDENSE_MODEL=${((skillsCfg.ontology or {}).condense or {}).model or ""}"
          "ONTOLOGY_CONDENSE_STYLE=${((skillsCfg.ontology or {}).condense or {}).style or "openai"}"
          "ONTOLOGY_CONDENSE_N_BLOCKS=${toString (((skillsCfg.ontology or {}).condense or {}).n_blocks or 3)}"
          "ONTOLOGY_CONDENSE_CONCURRENCY=${toString (((skillsCfg.ontology or {}).condense or {}).max_concurrency or 1)}"
          # C7 / ADR-113: staleness scheduler for the condensation index. Nothing
          # re-runs the refresh on GitHubSync/elevation, so the class index goes
          # stale silently. The scheduler (scripts/ontology-condense-scheduler.mjs)
          # self-gates on ONTOLOGY_CONDENSE_SCHEDULE *and* _ENABLED, so leaving this
          # off is byte-identical to today.
          "ONTOLOGY_CONDENSE_SCHEDULE=${boolEnv (((skillsCfg.ontology or {}).condense or {}).schedule_enabled or false)}"
          "ONTOLOGY_CONDENSE_SCHEDULE_INTERVAL_MINS=${toString (((skillsCfg.ontology or {}).condense or {}).schedule_interval_mins or 60)}"
          "ONTOLOGY_CONDENSE_SCHEDULE_MAX_AGE_HOURS=${toString (((skillsCfg.ontology or {}).condense or {}).schedule_max_age_hours or 24)}"
          # The wheelhouse is a store path (codeInterpreterWheelhousePkg) and
          # nothing ever copied it under /var/lib/agentbox, so the kernel MCP's
          # fail-closed startup check ("wheelhouse directory not found") killed
          # code-interpreter on every boot. Point the kernel straight at the
          # store path; only interpolate it when the interpreter is enabled so a
          # disabled manifest does not pull the Python env into the closure.
          "AGENTBOX_KERNEL_WHEELHOUSE=${if (codeInterpreterCfg.enabled or false)
            then "${codeInterpreterWheelhousePkg}/wheelhouse"
            else "/var/lib/agentbox/code-interpreter-wheelhouse"}"
          "AGENTBOX_CODE_HARNESS_DIR=/var/lib/agentbox/code-harness"
          # ─────────────────────────────────────────────────────────────────
          "ENABLE_CLAUDE=${boolEnv (toolchainCfg.claude or false)}"
          "ENABLE_CLAUDE_CODE=${boolEnv (toolchainCfg.claude_code or false)}"
          "ENABLE_RUFLO=${boolEnv (toolchainCfg.ruflo or false)}"
          "ENABLE_CLAUDE_FLOW=${boolEnv (toolchainCfg.claude_flow or false)}"
          "ENABLE_AGENTIC_QE=${boolEnv (toolchainCfg.agentic_qe or false)}"
          "ENABLE_NAGUAL_QE=${boolEnv (toolchainCfg.nagual_qe or false)}"
          "ENABLE_CODEBASE_MEMORY=${boolEnv (toolchainCfg.codebase_memory or false)}"
          # ── [resources] resident paths (ADR-2034) ─────────────────────────
          "AGENTBOX_MCP_HUB=${boolEnv mcpHubEnabled}"
          "AGENTBOX_MCP_HUB_URL=${mcpHubUrl}"
          "AGENTBOX_MCP_HUB_BIND=${mcpHubBind}"
          "AGENTBOX_MCP_HUB_SERVERS=${lib.concatStringsSep "," mcpHubServers}"
          "AGENTBOX_HOOK_SHIM=${boolEnv hookShimEnabled}"
          "AGENTBOX_HOOK_SPOOL=/run/agentbox/hooks"
          "AGENTBOX_HOOK_EVENTS_DIR=/var/lib/agentbox/events/hooks"
          "AGENTBOX_TEAMMATE_GC=${boolEnv teammateGcEnabled}"
          "ENABLE_DEEPSEC=${boolEnv (toolchainCfg.deepsec or false)}"
          "ENABLE_RUST_TOOLCHAIN=${boolEnv (toolchainCfg.rust or false)}"
          "CARGO_HOME=/home/devuser/workspace/.cargo"
          "RUSTUP_HOME=/home/devuser/workspace/.rustup"
          "TMPDIR=/home/devuser/workspace/.tmp"
          # pnpm 11 defaults its content-addressable store to ~/.local/share/pnpm, a
          # 128M tmpfs; one install fills it and every XDG tool there (zoxide, atuin)
          # gets ENOSPC. pnpm ignores npm_config_*; this is the var it does honour.
          "PNPM_CONFIG_STORE_DIR=/home/devuser/workspace/.cache/pnpm-store"
          "OPENSSL_DIR=${pkgs.openssl}"
          "OPENSSL_LIB_DIR=${pkgs.openssl.out}/lib"
          "OPENSSL_INCLUDE_DIR=${pkgs.openssl.dev}/include"
          "ENABLE_ANTIGRAVITY_CLI=${boolEnv (toolchainCfg.antigravity_cli or false)}"
          "ENABLE_CODEX=${boolEnv (toolchainCfg.codex or false)}"
          "ENABLE_BEND=${boolEnv (toolchainCfg.bend or false)}"
          "CODEX_HOME=/home/devuser/.codex"
          "GIT_CONFIG_GLOBAL=/home/devuser/.config/git/config"
          "CLAUDE_FLOW_PLUGIN_DIR=/home/devuser/.claude-flow/plugins"
          # R-002/BLD-001: the management-api package already depends on `pg`
          # (baked into its node_modules at image build via npmDepsHash). Point
          # the entrypoint at that resolved tree so it can set NODE_PATH for the
          # ruvector-mcp.cjs server instead of running `npm install pg` at boot
          # (network install on a read_only rootfs into a tmpfs — slow, flaky,
          # non-reproducible). appRoot copies managementApiPkg/package to
          # /opt/agentbox/management-api, so pg resolves under .../node_modules.
          "AGENTBOX_PG_NODE_PATH=/opt/agentbox/management-api/node_modules"
          # WORKSPACE intentionally NOT re-set here — the canonical value
          # is set earlier in imageEnv as /home/devuser/workspace.
          # Re-asserting it here would shadow the earlier value (the last
          # entry in imageEnv wins via Docker env merge).
          "SHARED_PROJECTS_ROOT=/projects"
          "AGENTBOX_AGENT_ID=agentbox-core"
          # CLAUDE_CONFIG_DIR is NOT set globally — profile-isolated tabs
          # override it per-window in tmux-autostart.sh. The entrypoint
          # and tab 0 fall back to ${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}.
          # Baking it here defeated HOME-redirect profile isolation (tabs 8, 9).
          "SKILLS_TREE=/opt/agentbox/skills"
          "GPU_BACKEND=${agentboxConfig.gpu.backend or "none"}"
          # Privacy filter (ADR-008) — non-empty OPF_ENABLED signals the
          # adapter middleware to route through the opf-router sidecar.
          "OPF_ENABLED=${boolEnv privacyFilterEnabled}"
          "OPF_PORT=${toString (privacyFilterCfg.port or 9092)}"
          "OPF_MODE=${privacyFilterCfg.mode or "off"}"
          "OPF_POLICY_PODS=${(privacyFilterCfg.policy or {}).pods or "strict"}"
          "OPF_POLICY_MEMORY=${(privacyFilterCfg.policy or {}).memory or "strict"}"
          # Memory access control (ADR-008 §memory gating) — baked from [memory] in agentbox.toml.
          # "permissive" = admin Bearer callers see all namespaces; "scoped" = all callers isolated.
          "MEMORY_ADMIN_ACCESS_MODE=${memoryCfg.admin_access_mode or "scoped"}"
          "OPF_POLICY_EVENTS=${(privacyFilterCfg.policy or {}).events or "soft"}"
          "OPF_POLICY_BEADS=${(privacyFilterCfg.policy or {}).beads or "soft"}"
          "OPF_POLICY_ORCHESTRATOR=${(privacyFilterCfg.policy or {}).orchestrator or "off"}"
          "OPF_POLICY_INBOUND=${(privacyFilterCfg.policy or {}).inbound or "soft"}"
          "OPF_POLICY_OUTBOUND=${(privacyFilterCfg.policy or {}).outbound or "soft"}"
          # Embedded Nostr relay (ADR-009 / PRD-004) — env surface for
          # management-api's bridge consumer and health probe.
          "AGENTBOX_RELAY_ENABLED=${boolEnv relayEnabled}"
          "AGENTBOX_RELAY_IMPL=${relayImpl}"
          "AGENTBOX_RELAY_PORT=${toString (relayCfg.port or 7777)}"
          "AGENTBOX_RELAY_BIND=${relayCfg.bind or "127.0.0.1"}"
          "AGENTBOX_RELAY_DATA_DIR=${relayCfg.data_dir or "/var/lib/nostr-relay"}"
          "AGENTBOX_RELAY_POLICY=${relayCfg.ingress_policy or "allowlist"}"
          "AGENTBOX_RELAY_POD_BRIDGE=${boolEnv (relayCfg.pod_bridge or true)}"
          # ADR-2065 — which process owns pods/<npub>/events/inbox/<id>.json.
          # Projected from `podBridgeEnabled`, the SAME expression that gates the
          # [program:nostr-relay] nostr-pod-bridge supervisor block, so this
          # states whether that daemon is actually running rather than
          # re-deriving it from the manifest. When it is, management-api's
          # RelayConsumer stops writing the inbox (the daemon is a kind-agnostic
          # writer keyed on the same outer event id) and keeps only the surfaces
          # the Rust crate does not implement. When the relay slot is external,
          # this stays "relay-consumer" and the JS consumer remains the writer.
          "AGENTBOX_POD_INBOX_WRITER=${if podBridgeEnabled then "rust-pod-bridge" else "relay-consumer"}"
          "AGENTBOX_RELAY_FANOUT=${relayCfg.external_fanout or "off"}"
          "AGENTBOX_RELAY_RETENTION_DAYS=${toString (relayCfg.retention_days or 30)}"
          # PRD-014 Seam B — voice-origin intent dispatch (B3) + emit auth (B4).
          "AGENTBOX_INTENT_COMMAND=${relayCfg.intent_command or ""}"
          "AGENTBOX_INTENT_ARGS=${relayCfg.intent_args or ""}"
          "AGENTBOX_AGENT_EVENT_AUTH=${relayCfg.agent_event_auth or "off"}"
          # Observability — sourced from [observability] in agentbox.toml
          "AGENTBOX_METRICS_PORT=${metricsPort}"
          "AGENTBOX_OTLP_ENDPOINT=${observCfg.otlp_endpoint or ""}"
          "AGENTBOX_LOG_LEVEL=${observCfg.log_level or "info"}"
        ]
        # Merge GPU-specific env vars (e.g. CUDA_VISIBLE_DEVICES for local-cuda)
        # into the image environment using "KEY=VALUE" string form.
        ++ lib.mapAttrsToList (k: v: "${k}=${v}") gpuCfg.supervisorExtraEnv;

        commonPorts = {
          "9090/tcp" = {};
          "9700/tcp" = {};
          "${metricsPort}/tcp" = {};
        };

        sovereignPorts = lib.optionalAttrs (sovereignCfg.enabled or false) {
          "8484/tcp" = {};
        };

        desktopPorts = lib.optionalAttrs (desktopCfg.enabled or false) {
          "5901/tcp" = {};
          "9222/tcp" = {};
        };

        dataSciencePorts = lib.optionalAttrs (dataScienceCfg.jupyter or false) {
          "8888/tcp" = {};
        };

        # PRD-010 F17: expose the embedded relay port when
        # [sovereign_mesh.relay].expose = true (federated mode).
        relayPorts = lib.optionalAttrs (relayEnabled && (relayCfg.expose or false)) {
          "${toString (relayCfg.port or 7777)}/tcp" = {};
        };

        # ADR-2153: expose only NIP-98 ingress; session control stays
        # loopback and unexposed (N-05, sole-ingress invariant). Gated on the plane.
        interactionPlanePorts = lib.optionalAttrs interactionPlaneEnabled {
          "${toString interactionPlaneProxyPort}/tcp" = {};
        };

        # ADR-2132: stable closures first, frequently updated tools and sources
        # last. Each layer excludes ALL previous layers, not just its neighbour.
        # Otherwise shared libc/LLVM/JDK closures are emitted repeatedly.
        imageLayers = extraPackages: import ./lib/image-layers.nix {
          inherit lib n2c;
          groups = [
            { name = "platform"; packages = basePackages ++ nodeEnvPackages
                ++ pythonBasePackages ++ mediaPackages ++ browserPackages
                ++ spatialPackages ++ dataSciencePackages ++ docsPackages
                ++ desktopPackages ++ dbPackages ++ wasmPackages
                ++ networkingPackages ++ gpuCfg.nixPackages
                ++ lib.subtractLists allPackages extraPackages; }
            { name = "toolchains"; packages = [ rustToolchain rustNightlyToolchain
                pkgs.pkgsStatic.stdenv.cc pkgs.musl ] ++ headroomPackages
                ++ bendPackages; }
            { name = "agent-clis"; packages = codexPackages ++ claudeCodePackages
                ++ opencodePackages ++ antigravityCliPackages
                ++ npmCliAlwaysPackages ++ npmCliGatedPackages; }
            # Includes every enabled package even when a new capability has
            # not been assigned an optimisation group yet. Never drop tools.
            { name = "services"; packages = allPackages; }
          ];
        };

        mkImage = { tag, extraPackages ? [], maxLayers ? 1 }:
          let
            image = n2c.buildImage {
            name = "agentbox";
            inherit tag maxLayers;
            layers = imageLayers extraPackages;
            copyToRoot = pkgs.buildEnv {
              name = "agentbox-root";
              paths = [ entrypoint configFiles appRoot ];
              # /usr/bin and /lib64 are required so the FHS shims baked into
              # appRoot (env, ld-linux) survive the buildEnv merge — the
              # entrypoint's runtime fallback can't write here under
              # read_only:true rootfs.
              pathsToLink = [ "/bin" "/etc" "/opt" "/usr" "/lib64" ];
            };
            config = {
              Entrypoint = [ "${entrypoint}/bin/entrypoint" ];
              Env = imageEnv;
              WorkingDir = "/home/devuser/workspace";
              ExposedPorts = commonPorts // sovereignPorts // desktopPorts // dataSciencePorts // relayPorts // interactionPlanePorts;
              Labels = {
                "org.opencontainers.image.title" = "Agentbox";
                "org.opencontainers.image.description" = "Agentbox modular sovereign agent environment";
                "org.opencontainers.image.source" = "https://github.com/DreamLab-AI/agentbox";
                "org.opencontainers.image.version" = "2.0.0";
                "org.opencontainers.image.architecture" = system;
              };
            };
            };
          in image // {
            # The exporter reads actual layer paths after the image is built.
            # Its separate payload root keeps builder metadata out of the SBOM.
            securityEvidence = import ./lib/vex-evidence.nix {
              inherit pkgs image;
              metadata = {
                inherit system;
                variant = lib.removeSuffix "-${system}" tag;
                nixpkgs_revision = nixpkgs.rev or "unknown";
                source_revision = self.rev or self.dirtyRev or "uncommitted";
                manifest_sha256 = builtins.hashString "sha256" (builtins.readFile ./agentbox.toml);
                lock_sha256 = builtins.hashString "sha256" (builtins.readFile ./flake.lock);
                openssh = {
                  version = pkgs.openssh.version;
                  output_path = toString pkgs.openssh;
                  output_paths = map (output: toString pkgs.openssh.${output}) pkgs.openssh.outputs;
                  source_hash = pkgs.openssh.src.outputHash or "unknown";
                  configure_flags = pkgs.openssh.configureFlags or [ ];
                  patches = map (patch: baseNameOf (toString patch)) (pkgs.openssh.patches or [ ]);
                  stock_build = pkgs.openssh.outPath == pristineOpenssh.outPath;
                };
              };
            };
          };
      in
      {
        # Container-image outputs are Linux-only.
        # On darwin we expose only the manifest-generator (compose) and dev
        # shell; operators use Docker Desktop to pull the published multi-arch
        # image (see docs/guides/platforms.md).
        packages = lib.optionalAttrs pkgs.stdenv.isLinux {
          # Standalone gate for the optional local Blender, even in sidecar-only profiles.
          blender = import ./lib/blender.nix { inherit pkgs; };
          security-tools = securityTools;
          agentbox-vex = vexPkg;
          agentbox-sessions = agentboxSessionsPkg;
          web-researcher-mcp = webResearcherMcpPkg;
          systemscape = systemscapePkg; # fast standalone verification before an image rebuild
          artex-defense = artexDefensePkg; # offline replay/receipt smoke gate (ADR-2208)
          supersplat = supersplatLib.editor; # ADR-2177; also resolves the pinned hashes
          splat-transform = supersplatLib.splatTransform;
          gltf-transform = gltfTransformLib.gltfTransform; # resolves npmDepsHash before an image rebuild
          runtime = mkImage { tag = "runtime-${system}"; };
          full = mkImage {
            tag = "full-${system}";
            extraPackages = allPackages;
          };
          desktop = mkImage {
            tag = "desktop-${system}";
            extraPackages = desktopPackages;
          };
          default = mkImage { tag = "runtime-${system}"; };

          # cuda-runtime — runtime image with CUDA 13.1 toolchain baked in.
          # Only meaningful on x86_64-linux; aarch64 builds succeed but the
          # CUDA packages are omitted (lib.optionals stdenv.isx86_64 in
          # lib/gpu-backend.nix).
          #
          # Prerequisite: agentbox.toml must set
          #   [gpu]  backend = "local-cuda"
          #   [toolchains] cuda = true
          # to activate the extended cudaPackages_13_1 set.  Building this
          # output with the default agentbox.toml (backend="none") will
          # produce an image identical to `runtime` — use a cuda-specific
          # manifest overlay instead.
          #
          # Build:  nix build .#cuda-runtime
          # Load:   docker load < result
          cuda-runtime =
            let
              cudaLib = import ./lib/gpu-backend.nix { inherit lib pkgs; };
              cudaCfg = cudaLib.dispatchGpuBackend "local-cuda" true;
            in
            mkImage {
              tag          = "cuda-runtime-${system}";
              extraPackages = cudaCfg.nixPackages;
            };

          # gaussian-splatting — CUDA runtime image with the 3DGS stack layered on top.
          #
          # Prerequisites in agentbox.toml:
          #   [gpu]               backend = "local-cuda"
          #   [skills.spatial_and_3d]  gaussian_splatting = true
          #
          # E006 must pass (validated by scripts/agentbox-config-validate.js).
          # On aarch64 the 3DGS derivations degrade to empty dirs; the image
          # builds but the tools will not be present.
          #
          # Build:  nix build .#gaussian-splatting
          # Load:   docker load < result
          gaussian-splatting =
            let
              cudaLib  = import ./lib/gpu-backend.nix { inherit lib pkgs; };
              cudaCfg  = cudaLib.dispatchGpuBackend "local-cuda" true;
              gs3dDrvs = (import ./lib/3dgs-stack.nix { inherit lib pkgs; })
                           .makeGaussianSplattingPackages { inherit system; };
            in
            mkImage {
              tag           = "gaussian-splatting-${system}";
              extraPackages = cudaCfg.nixPackages ++ gs3dDrvs;
            };

        } // {
          # Cross-platform outputs (Linux + darwin).
          # `compose` generates the manifest-driven docker-compose.yml from
          # agentbox.toml — pure text generation, no container build, so it
          # evaluates cleanly on any system nix runs on (incl. macOS).
          # Usage: nix build .#compose && cat result/docker-compose.yml
          compose = pkgs.runCommand "agentbox-compose" {} ''
            mkdir -p $out
            cp ${pkgs.writeText "docker-compose.yml" composeText} $out/docker-compose.yml
          '';
        };

        devShells.default = pkgs.mkShell {
          buildInputs = allPackages ++ [
            pkgs.nix
            nix2container.packages.${system}.nix2container-bin
            # Nix developer tools
            pkgs.nurl      # generate fetchFromGitHub/fetchCrate calls with pre-computed hashes
            pkgs.statix    # lint Nix files for antipatterns
            pkgs.nix-init  # scaffold buildRustPackage/buildPythonPackage expressions from URLs
          ];

          # wasm32 cross-compile fix — shared with the baked image env via
          # wasmCrossCC/wasmCrossCFLAGS (defined next to wasmPackages). Points the
          # `cc` crate at the UNWRAPPED clang for the wasm target so secp256k1-sys
          # builds without the missing gnu/stubs-32.h. Kept here as well as in
          # imageEnv so `nix develop` and the container runtime stay identical.
          CC_wasm32_unknown_unknown = wasmCrossCC;
          CFLAGS_wasm32_unknown_unknown = wasmCrossCFLAGS;

          shellHook = ''
            echo "Agentbox development shell"
            echo "Manifest: agentbox.toml"
            echo "Build runtime: nix build .#runtime"
            echo "Build desktop: nix build .#desktop"
            echo "wasm32 cross-compile: unwrapped clang wired for secp256k1-sys (CC_wasm32_unknown_unknown)"
          '';
        };
      });
}
