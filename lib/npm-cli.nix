# lib/npm-cli.nix
#
# Generic helper for packaging arbitrary npm global CLIs as Nix derivations.
#
# Usage:
#   makeNpmCli {
#     pkgName         = "ruvector";        # npm package name (may be scoped)
#     version         = "0.2.23";          # exact semver — no ^ or ~
#     sha256          = "sha256-…";        # nix hash of the .tgz from npm registry
#     nodeModulesHash = "sha256-…";        # nix hash of the resolved node_modules tree
#     bin             = "ruvector";        # binary name that ends up in $out/bin
#     extraEnv        = { CHROME_PATH=…; }; # optional env-var wrapper (default {})
#     extraFiles      = { "bin/foo" = "${fooBinary}/bin/foo"; }; # optional: store
#                       paths planted into the package tree (package-relative
#                       dest → source), for launchers whose postinstall would
#                       otherwise download a binary at first run (default {})
#     runtimeDependencies = { puppeteer = "25.10.0"; }; # optional exact
#                       dependencies injected before resolution when upstream
#                       declares a required runtime solely as a prunable peer
#     extraArgs       = [ "--config" "/nix/store/..." ]; # optional wrapper
#                       arguments inserted before user-supplied CLI arguments
#   }
#
# Two-stage construction (the FOD-node_modules pattern):
#
#   Stage 1 (FOD):  fetchurl pulls <pkgName>-<version>.tgz from registry.npmjs.org.
#                   sha256 verifies the tarball.
#
#   Stage 2 (FOD):  a separate fixed-output derivation runs `npm install
#                   --production --ignore-scripts --legacy-peer-deps` against
#                   the unpacked tarball. Because this derivation declares
#                   outputHash = nodeModulesHash, Nix permits network access
#                   inside the sandbox (FODs are hash-verified, so the sandbox
#                   no longer needs to enforce hermeticity at the network
#                   layer). The output is a tree under $out/lib/<pname>/
#                   containing both the package source and a fully populated
#                   node_modules/ directory.
#
#   Stage 3 (regular derivation): a thin mkDerivation copies the FOD output
#                   into $out and writes the bash wrapper at $out/bin/<bin>.
#                   No network needed here.
#
# Why two FODs and not one combined FOD:
#   The tarball is small and content-addressed by upstream; we want it
#   tracked separately so a version bump invalidates only stage 1+2, while
#   `extraEnv` changes only invalidate stage 3.
#
# Why we cannot do `npm install` in a regular derivation:
#   Nix's sandbox blocks network access for non-FOD builds. Pre-2026-04-25
#   the helper relied on `sandbox = false` working around it; that broke
#   reproducibility and silently failed for any operator with a default
#   nix.conf. The FOD approach is the canonical fix used by buildNpmPackage.
#
# Hash derivation procedure (run once per version bump):
#   1. nix-prefetch-url https://registry.npmjs.org/<pkg>/-/<pkg>-<ver>.tgz
#      → set sha256 = <result-as-sri>
#   2. Set nodeModulesHash = lib.fakeHash, then run `nix build .#runtime`.
#      Nix will print:
#          hash mismatch in fixed-output derivation
#          specified: sha256-AAAAA…
#          got:       sha256-<real>
#      Paste <real> back into nodeModulesHash. Re-run.
#   3. The prefetch helper at scripts/prefetch-hashes.sh resolves both
#      hashes in one sweep — see its `--cli` flag.
#
# fakeHash sentinel:
#   When sha256 = lib.fakeHash, the derivation evaluates and prints a
#   prefetch hint to stderr at fetch time, then fails with a hash-mismatch
#   error pointing at the registry URL. nodeModulesHash uses the same
#   sentinel + prefetch helper.
#
# Version bump checklist:
#   1. Update version = "…" in flake.nix (the caller site).
#   2. Set both sha256 and nodeModulesHash to lib.fakeHash.
#   3. Run ./scripts/prefetch-hashes.sh (resolves both, patches in-place).
#   4. Renovate custom-manager in renovate.json detects the version bump
#      automatically.

# R-002/BLD-001 (deferred remainder):
#   The `pg` runtime install handled at boot via `npm install pg` is now
#   eliminated WITHOUT a new makeNpmCli pin — pg is already a baked dependency
#   of the management-api derivation (npmDepsHash-pinned), and flake.nix exports
#   AGENTBOX_PG_NODE_PATH=/opt/agentbox/management-api/node_modules so the
#   entrypoint sets NODE_PATH instead of installing. No SRI hash work needed.
#
#   TODO (R-002): migrate the remaining `npx -y <pkg>@latest` invocations
#   (notably chrome-devtools-mcp and the playwright CLI) onto makeNpmCli pins
#   with real SRI hashes. Deferred here because resolving those hashes requires
#   network (nix-prefetch-url against registry.npmjs.org / the node_modules
#   FOD), which is not available in the refactor sandbox. Run
#   ./scripts/prefetch-hashes.sh --cli on a networked build host to realise the
#   hashes, then add makeNpmCli call sites in flake.nix. Note chrome-devtools-mcp
#   actually runs inside the browsercontainer image, not the agentbox image.

{ lib, pkgs }:

let
  # Build the registry URL for a given (possibly scoped) package name + version.
  # npm's tarball naming convention for scoped packages:
  #   @scope/name  →  https://registry.npmjs.org/@scope/name/-/name-<ver>.tgz
  # (the tarball basename is always the un-scoped name)
  registryUrl = pkgName: version:
    let
      isScoped = lib.hasPrefix "@" pkgName;
      baseName  =
        if isScoped
        then lib.last (lib.splitString "/" pkgName)
        else pkgName;
      # URL-encode the leading "@" for scoped packages to satisfy fetchurl
      encodedPkgName =
        if isScoped
        then lib.replaceStrings ["@"] ["%40"] pkgName
        else pkgName;
    in
    "https://registry.npmjs.org/${encodedPkgName}/-/${baseName}-${version}.tgz";

in

{
  makeNpmCli = {
    pkgName,
    version,
    sha256,
    nodeModulesHash,
    bin,
    # Extra bin aliases: attrset of wrapper name → package-relative entry
    # path (e.g. a bin shipped by a DEPENDENCY inside node_modules). Each
    # emits an additional $out/bin/<name> wrapper over the same tree. Only
    # stage 3 (the wrapper derivation) changes — the tarball and
    # node_modules FODs and their pinned hashes are untouched.
    extraBins ? {},
    extraEnv ? {},
    extraArgs ? [],
    # Files planted into the package tree after `npm install`: attrset of
    # package-relative destination → store path. Use for npm "launcher"
    # packages whose postinstall downloads a platform binary into their own
    # tree on first run — impossible from the read-only store — so the
    # prefetched artefact is baked where the launcher expects it. Stage 3
    # only; the pinned tarball/node_modules hashes are untouched.
    extraFiles ? {},
    # Exact dependencies to promote into package.json before npm resolves the
    # tree. This is intentionally distinct from peer resolution: npm marks a
    # root package's peer as dev in package-lock.json, so production pruning can
    # remove a CLI's required runtime even with --include=peer.
    runtimeDependencies ? {},
    # Optional reviewed dependency closure. npm ci refuses manifest/lock drift.
    packageLock ? null,
    # npm's legacy peer-dependency mode is required by most of the historical
    # CLI graph, but packages such as Mermaid declare a required runtime only
    # as a peer. Disable this per-package so npm resolves that peer into the
    # immutable node_modules tree.
    legacyPeerDeps ? true,
    # Strip devDependencies (and peerDependencies/peerDependenciesMeta)
    # from package.json before `npm install`. Required for upstream
    # packages whose published tarball references private monorepo deps
    # in devDependencies — e.g. wrangler's `@cloudflare/cli`,
    # `@cloudflare/codemod`, etc. that don't exist on the public registry.
    # Modern npm (>=10) resolves the full graph before pruning, so
    # `--omit=dev` alone is insufficient. Off by default to keep the
    # existing nodeModulesHashes valid for other CLIs.
    stripDevDeps ? false,
  }:
    let
      # Placeholder-detection. Returning a substituted SRI means the derivation
      # still EVALUATES cleanly — the hash mismatch fails at realisation time
      # with Nix's standard "expected vs got" message, and the preFetch hint
      # below points the operator at the resolver command. Eval-time throws
      # broke every flake consumer including nix flake check and nix eval.
      _placeholder    = "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
      isFakeTarball   = sha256          == _placeholder || sha256          == lib.fakeHash;
      isFakeNodeMods  = nodeModulesHash == _placeholder || nodeModulesHash == lib.fakeHash;
      effectiveTarHash    = if isFakeTarball  then _placeholder else sha256;
      effectiveModulesHash = if isFakeNodeMods then _placeholder else nodeModulesHash;

      tarFakeHashHint = ''
        echo "========================================" >&2
        echo "agentbox npm-cli: ${pkgName}@${version} (tarball)" >&2
        echo "sha256 is still the placeholder. Compute the real hash:" >&2
        echo "  nix-prefetch-url ${registryUrl pkgName version}" >&2
        echo "Then convert to SRI form:" >&2
        echo "  nix hash to-sri --type sha256 <base32-output>" >&2
        echo "Or run: ./scripts/prefetch-hashes.sh --cli" >&2
        echo "========================================" >&2
      '';

      tarball = pkgs.fetchurl {
        url    = registryUrl pkgName version;
        sha256 = effectiveTarHash;
      };

      # Safely derive a Nix pname from the package name (strip scope prefix).
      pname = lib.replaceStrings ["@" "/"] ["" "-"]
                (lib.removePrefix "@" pkgName);

      # Build the env-var preamble for the wrapper script.
      envPreamble = lib.concatStringsSep "\n"
        (lib.mapAttrsToList (k: v: "export ${k}=${lib.escapeShellArg v}") extraEnv);
      wrapperArgs = lib.optionalString (extraArgs != [])
        (" " + lib.escapeShellArgs extraArgs);

      # ---- Stage 2: FOD that resolves node_modules. ------------------------
      # Network is permitted because outputHash is declared. The output is
      # the package directory with a populated node_modules/ subtree.
      packageWithDeps = pkgs.stdenv.mkDerivation {
        pname  = "${pname}-with-deps";
        inherit version;

        src = tarball;
        sourceRoot = "package";

        nativeBuildInputs = [
          pkgs.nodejs_22
          pkgs.cacert
        ];

        dontBuild = true;
        dontFixup = true;

        # The FOD machinery requires a deterministic install. We pass the
        # same flags that buildNpmPackage uses, plus --legacy-peer-deps for
        # the same reason as before (overly-strict peerOptional decls in
        # the npm graph would otherwise break random installs).
        #
        installPhase = ''
          runHook preInstall

          export HOME="$TMPDIR"
          export SSL_CERT_FILE="${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt"
          export NODE_EXTRA_CA_CERTS="$SSL_CERT_FILE"

          ${lib.optionalString stripDevDeps ''
            # Some upstream CLIs (e.g. wrangler) ship published tarballs whose
            # devDependencies reference private monorepo packages that are
            # not on the public npm registry. Modern npm (>=10) resolves the
            # full dep graph before pruning, so `--omit=dev` alone is not
            # enough — npm 404s on the private packages and aborts. We strip
            # devDependencies (and the related peerDependencies metadata if
            # present) from package.json so npm never tries to resolve them.
            node -e '
              const fs = require("fs");
              const pkg = JSON.parse(fs.readFileSync("package.json", "utf8"));
              delete pkg.devDependencies;
              fs.writeFileSync("package.json", JSON.stringify(pkg, null, 2));
            '
          ''}

          ${lib.optionalString (runtimeDependencies != {}) ''
            # Promote required runtime peers to ordinary, exact dependencies.
            # Passing JSON as an argv value avoids shell interpolation of npm
            # package names (including scoped names).
            node -e '
              const fs = require("fs");
              const pkg = JSON.parse(fs.readFileSync("package.json", "utf8"));
              const injected = JSON.parse(process.argv[1]);
              pkg.dependencies = Object.assign(pkg.dependencies || {}, injected);
              for (const name of Object.keys(injected)) {
                if (pkg.devDependencies) delete pkg.devDependencies[name];
              }
              fs.writeFileSync("package.json", JSON.stringify(pkg, null, 2));
            ' ${lib.escapeShellArg (builtins.toJSON runtimeDependencies)}
          ''}

          # Ensure deterministic timestamps inside node_modules so that
          # outputHashMode = "recursive" + content addressing yields a stable
          # hash. SOURCE_DATE_EPOCH defaults to 1 inside Nix builds.
          ${lib.optionalString (packageLock != null) "cp ${packageLock} package-lock.json"}
          npm ${if packageLock != null then "ci" else "install"} \
            ${if legacyPeerDeps then "--production" else "--omit=dev --include=peer"} \
            --ignore-scripts \
            ${lib.optionalString legacyPeerDeps "--legacy-peer-deps"} \
            --no-fund \
            --no-audit \
            --no-progress 1>&2

          mkdir -p $out
          cp -r . $out/

          runHook postInstall
        '';

        outputHashAlgo = "sha256";
        outputHashMode = "recursive";
        outputHash     = effectiveModulesHash;

        # Surface a hint at fetch-time when the placeholder hash is in use.
        # The `passthru` keeps the hint discoverable via `nix eval`.
        preFetch = lib.optionalString isFakeNodeMods ''
          echo "========================================" >&2
          echo "agentbox npm-cli: ${pkgName}@${version} (node_modules FOD)" >&2
          echo "nodeModulesHash is still the placeholder. The first build" >&2
          echo "will print the real hash via Nix's standard hash-mismatch" >&2
          echo "message. Run ./scripts/prefetch-hashes.sh --cli to" >&2
          echo "resolve every fakeHash in one sweep." >&2
          echo "========================================" >&2
        '';
      };

    in
    # ---- Stage 3: thin wrapper derivation; no network needed. ------------
    # We use packageWithDeps as our `src` so stdenv has something to unpack
    # (a no-op for directories — it copies into the build dir). This keeps
    # stdenv happy without forcing dontUnpack tricks.
    pkgs.stdenv.mkDerivation {
      inherit pname version;

      # Surface fakeHash hints from stage 1 here too.
      preFetch = lib.optionalString isFakeTarball tarFakeHashHint;

      src = packageWithDeps;
      dontBuild = true;

      # python3 for node-gyp (the better-sqlite3 native bridge below); the C++
      # toolchain and gnumake come from stdenv.
      nativeBuildInputs = [ pkgs.python3 ];

      installPhase = ''
        runHook preInstall

        # Install package tree under $out/lib/<pname>
        mkdir -p $out/lib/${pname}
        cp -r ./. $out/lib/${pname}/

        ${lib.optionalString (pkgName == "ruflo" && version == "3.80.9") ''
          # 2026-11-29: Nix templates are 0444. init copies signed helpers byte-for-byte
          # then regenerates statusline.cjs; re-init also overwrites skills. Both fail
          # EACCES as a non-root user unless copied destinations are owner-writable.
          # Change destination permissions only; never template bytes/signatures.
          # Drop when upstream copies helpers owner-writable and non-root init/re-init pass.
          patch -d "$out/lib/${pname}" -p1 < ${./patches/ruflo-writable-helper-copies.patch}
        ''}

        # ---- Sharp <0.33 native-binary loader bridge --------------------
        # Stage 2's `npm install --ignore-scripts` skips sharp's postinstall
        # hook, which is the step that copies the platform native binary
        # into <sharp-pkg>/build/Release/sharp-<platform>.node. The companion
        # @img/sharp-<platform> package IS installed as a regular dep and
        # ships the same binary at lib/sharp-<platform>.node. We bridge the
        # two so sharp@<0.33's relative-require loader resolves the binary
        # without needing network access at build time. Idempotent: a no-op
        # when sharp is absent or already wired correctly. Covers ruflo,
        # @claude-flow/cli, and any other consumer that depends on sharp.
        nm="$out/lib/${pname}/node_modules"
        for plat in linux-x64 linuxmusl-x64 linux-arm64 linuxmusl-arm64 darwin-x64 darwin-arm64; do
          if [ -d "$nm/@img/sharp-$plat/lib" ] \
             && [ -d "$nm/sharp" ] \
             && [ ! -e "$nm/sharp/build/Release/sharp-$plat.node" ]; then
            mkdir -p "$nm/sharp/build/Release"
            ln -s "../../../@img/sharp-$plat/lib/sharp-$plat.node" \
                  "$nm/sharp/build/Release/sharp-$plat.node"
          fi
        done

        # ---- better-sqlite3 native-binary bridge ------------------------
        # Stage 2's `npm install --ignore-scripts` skips better-sqlite3's
        # install hook ("prebuild-install || node-gyp rebuild"), so no native
        # better_sqlite3.node is produced. agentdb (bundled by @claude-flow/cli,
        # ruflo, and agentic-qe) pins better-sqlite3@^11.8.1 and, finding no
        # native binary, silently falls back to the sql.js WASM backend whose
        # write/WAL/delete paths drop data without erroring. Compile the binary
        # here, offline, from better-sqlite3's vendored deps/ against Node 22
        # headers (ABI 127 — v11 builds cleanly). --nodedir keeps node-gyp off
        # the network. Idempotent: skips any instance already carrying a binary.
        export HOME="$TMPDIR"
        export npm_config_nodedir="${pkgs.nodejs_22}"
        _node_gyp="${pkgs.nodejs_22}/lib/node_modules/npm/node_modules/node-gyp/bin/node-gyp.js"
        # Process-substitution (not `find | while`) so the loop runs in THIS
        # shell — a piped `while` is a subshell where `exit 1` cannot fail the
        # derivation, which is exactly how the broken binary shipped silently.
        while read -r _bsq3; do
          _has_build_binary=false
          [ -e "$_bsq3/build/Release/better_sqlite3.node" ] && _has_build_binary=true
          _has_prebuild=false
          [ -e "$_bsq3/prebuilds/linux-x64.node" ] && _has_prebuild=true

          if [ -f "$_bsq3/binding.gyp" ] && [ "$_has_build_binary" = false ] && [ "$_has_prebuild" = false ]; then
            # No native binary at all — compile from source.
            rm -rf "$_bsq3/build"
            if ( cd "$_bsq3" \
                 && PATH="${pkgs.nodejs_22}/bin:$PATH" \
                    ${pkgs.nodejs_22}/bin/node "$_node_gyp" \
                       rebuild --release --nodedir="${pkgs.nodejs_22}" 1>&2 ) \
               && [ -e "$_bsq3/build/Release/better_sqlite3.node" ]; then
              echo "better-sqlite3 native bridge: built ''${_bsq3#$out/lib/${pname}/}" >&2
            else
              echo "ERROR better-sqlite3 native bridge: FAILED to build ''${_bsq3#$out/lib/${pname}/}" >&2
              echo "      agentdb would silently use the data-losing WASM fallback — aborting." >&2
              exit 1
            fi
          elif [ "$_has_prebuild" = true ]; then
            echo "better-sqlite3 native bridge: prebuild present ''${_bsq3#$out/lib/${pname}/}" >&2
          fi
        done < <(find "$out/lib/${pname}" -type d -path '*/node_modules/better-sqlite3')

        # ---- aidefence presence probe (ruflo #2670 / upstream ADR-165) ---
        # Prompt-injection defence in ruflo is structurally easy to lose:
        # @claude-flow/aidefence is an OPTIONAL dependency, lazily import()ed,
        # and every gate fails OPEN when it is absent — #2670 shipped a tree
        # where the defence was silently dead. The #2670 fix added a zero-dep
        # built-in engine (builtin-aidefence.js) inside @claude-flow/cli.
        # Whenever this closure ships @claude-flow/cli, assert that at least
        # one of the two engines is actually present; a future version bump
        # that drops both must break the build, not ship a container whose
        # injection defence no-ops. (Probe mirrors `claude-flow doctor`.)
        while read -r _cfcli; do
          _aid_pkg="$(dirname "$(dirname "$_cfcli")")/@claude-flow/aidefence"
          _aid_builtin="$(find "$_cfcli" -name 'builtin-aidefence.js' -print -quit 2>/dev/null)"
          if [ -d "$_aid_pkg" ] || [ -n "$_aid_builtin" ]; then
            echo "aidefence probe: engine present in ''${_cfcli#$out/lib/${pname}/} ($([ -d "$_aid_pkg" ] && echo package || echo builtin))" >&2
          else
            echo "ERROR aidefence probe: neither @claude-flow/aidefence nor builtin-aidefence.js" >&2
            echo "      found under ''${_cfcli#$out/lib/${pname}/} — injection defence would fail OPEN" >&2
            echo "      at runtime (ruflo #2670). Never ship that state — aborting." >&2
            exit 1
          fi
        done < <(find "$out/lib/${pname}" -type d -path '*/node_modules/@claude-flow/cli')

        # Resolve the entry-point from package.json "bin" field.
        # We use node to parse it so we handle both string and object forms.
        # Empty-string literals are written via [].join() to sidestep Nix
        # indented-string quote-escape rules and the outer shell quoting
        # around node -e.
        cd $out/lib/${pname}
        entry=$(${pkgs.nodejs_22}/bin/node -e "
          const p = require('./package.json');
          const b = p.bin;
          const EMPTY = [].join();
          if (!b) { process.stdout.write(EMPTY); process.exit(0); }
          if (typeof b === 'string') { process.stdout.write(b); process.exit(0); }
          const key = ${lib.escapeShellArg (builtins.toJSON bin)};
          process.stdout.write(b[key] || Object.values(b)[0] || EMPTY);
        " 2>/dev/null || true)

        if [ -z "$entry" ]; then
          if [ -f "bin/${bin}" ]; then
            entry="bin/${bin}"
          elif [ -f "bin/${bin}.js" ]; then
            entry="bin/${bin}.js"
          elif [ -f "cli.js" ]; then
            entry="cli.js"
          else
            entry="index.js"
          fi
        fi

        mkdir -p $out/bin
        cat > $out/bin/${bin} <<WRAPPER
      #!/bin/sh
      ${envPreamble}
      exec ${pkgs.nodejs_22}/bin/node $out/lib/${pname}/$entry${wrapperArgs} "\$@"
      WRAPPER
        chmod +x $out/bin/${bin}

        # Extra bin aliases (see extraBins docstring above).
        ${lib.concatStringsSep "\n" (lib.mapAttrsToList (aliasName: relEntry: ''
        if [ ! -f "$out/lib/${pname}/${relEntry}" ]; then
          echo "ERROR extraBins: ${relEntry} not found in ${pkgName}@${version} tree" >&2
          exit 1
        fi
        cat > $out/bin/${aliasName} <<WRAPPER
      #!/bin/sh
      ${envPreamble}
      exec ${pkgs.nodejs_22}/bin/node $out/lib/${pname}/${relEntry}${wrapperArgs} "\$@"
      WRAPPER
        chmod +x $out/bin/${aliasName}
        '') extraBins)}

        # Extra files (see extraFiles docstring above).
        ${lib.concatStringsSep "\n" (lib.mapAttrsToList (relDest: srcPath: ''
        mkdir -p "$(dirname "$out/lib/${pname}/${relDest}")"
        cp "${srcPath}" "$out/lib/${pname}/${relDest}"
        chmod 755 "$out/lib/${pname}/${relDest}"
        '') extraFiles)}

        # Prune dangling symlinks left by `npm install --production
        # --ignore-scripts` (optional platform-native deps like sharp create
        # links to packages npm never installed). nixpkgs' noBrokenSymlinks
        # fixup hard-fails on them (first hit: wrangler 4.125.0 →
        # @img/sharp-linux-x64). Pruning here (stage 3, post-copy) leaves the
        # stage-2 FOD — and therefore nodeModulesHash — untouched.
        find "$out/lib/${pname}" -xtype l -print -delete 2>/dev/null | \
          sed 's/^/  pruned dangling symlink: /' >&2 || true

        runHook postInstall
      '';

      passthru = {
        inherit packageWithDeps tarball;
      };

      meta = {
        description = "npm CLI: ${pkgName} @ ${version}";
        mainProgram  = bin;
      };
    };
}
