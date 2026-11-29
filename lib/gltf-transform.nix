# lib/gltf-transform.nix
#
# glTF web-optimisation tools: the gltf-transform CLI and KTX-Software.
# Gated on [skills.spatial_and_3d].gltf_optimise.
#
# Upstream: github.com/donmccurdy/glTF-Transform (MIT),
#           github.com/KhronosGroup/KTX-Software (Apache-2.0, nixpkgs ktx-tools)
#
# `gltfTransform` is @gltf-transform/cli, packaged from the published npm
# tarball (already built: dist/ ships in it), on the splat-transform pattern in
# lib/supersplat.nix. Its runtime dependencies are pinned by the committed
# gltf-transform.package-lock.json, generated with
#   npm install --package-lock-only --ignore-scripts --before=2026-11-25T00:00:00Z
# from the tarball's package.json minus devDependencies and scripts, which
# postPatch strips the same way so the two match.
#
# Native code: sharp (texture resize/WebP/AVIF) loads a prebuilt addon,
# @img/sharp-linux-<arch>, against a bundled libvips, @img/sharp-libvips-linux-<arch>
# (LGPL-3.0-or-later, unmodified). The lock records no `libc` field for sharp's
# musl builds, so npm installs those next to the glibc ones, plus the wasm32
# fallback; preFixup keeps only this platform's glibc pair, since autoPatchelf
# fails on foreign ELF. meshoptimizer, draco3dgltf, mikktspace and watlas are
# WebAssembly and need nothing.
#
# KTX2: `gltf-transform etc1s` / `uastc` / `ktxfix` shell out to `ktx`
# (KTX-Software 4.3+; `toktx` before that), found with `command -v`. The
# wrapper prefixes ktx-tools onto PATH so the commands work regardless of the
# caller's PATH; `ktxTools` also goes on PATH itself so `ktx`/`toktx` are
# usable directly. basisu (basis-universal) is not in the pinned nixpkgs and is
# not needed: `ktx create --encode basis-lz|uastc` embeds the Basis encoder.
#
# installCheck runs the CLI and loads sharp from $out, so a broken RPATH fails
# the build rather than the first user.
#
# Hash-resolution procedure:
#   1. Update cliVersion below; regenerate gltf-transform.package-lock.json as
#      above; set cliSrcHash to the registry's dist.integrity for the tarball.
#   2. Set cliNpmHash to lib.fakeHash.
#   3. On the host: nix build .#gltf-transform; copy the "got:" hash into
#      cliNpmHash.
#   4. Commit the resolved hash.

{ lib, pkgs }:

let
  cliVersion = "4.5.1"; # npm latest on 2026-11-28 (published 2026-09-28)
  # The registry's own dist.integrity for the tarball.
  cliSrcHash = "sha512-TNPU20U7caqUpyXdbqobQueUjWmrdEhsZeno77MGJJCyiV1EyrC5yOE+aFrpxPli45VSk6aNT0FHAed8LE7ecg==";
  # Resolved on the host from the reviewed lock with pinned prefetch-npm-deps.
  cliNpmHash = "sha256-8MPXnv8hp12BWUIi3xC4KhiLijqHjfwdX43rkOry44c=";

  sharpArch = if pkgs.stdenv.hostPlatform.isAarch64 then "arm64" else "x64";

  ktxTools = pkgs.ktx-tools;

  gltfTransform = pkgs.buildNpmPackage {
    pname = "gltf-transform";
    version = cliVersion;
    src = pkgs.fetchurl {
      url  = "https://registry.npmjs.org/@gltf-transform/cli/-/cli-${cliVersion}.tgz";
      hash = cliSrcHash;
    };
    postPatch = ''
      cp ${./gltf-transform.package-lock.json} package-lock.json
      ${pkgs.nodejs}/bin/node -e '
        const fs = require("fs");
        const p = JSON.parse(fs.readFileSync("package.json"));
        delete p.devDependencies; delete p.scripts;
        fs.writeFileSync("package.json", JSON.stringify(p, null, 2) + "\n");
      '
    '';
    npmDepsHash = cliNpmHash;
    npmFlags = [ "--ignore-scripts" ];
    dontNpmBuild = true; # the tarball ships dist/ already built

    nativeBuildInputs = [ pkgs.autoPatchelfHook pkgs.makeWrapper ];
    buildInputs = [ pkgs.stdenv.cc.cc.lib ];

    # Keep only this platform's glibc sharp addon and libvips (see header).
    preFixup = ''
      img=$out/lib/node_modules/@gltf-transform/cli/node_modules/@img
      if [ -d "$img" ]; then
        find "$img" -mindepth 1 -maxdepth 1 -type d \
          ! -name colour \
          ! -name sharp-linux-${sharpArch} \
          ! -name sharp-libvips-linux-${sharpArch} \
          -print0 | xargs -0 -r rm -r
      fi
    '';

    postFixup = ''
      wrapProgram $out/bin/gltf-transform \
        --prefix PATH : ${lib.makeBinPath [ ktxTools ]}
    '';

    doInstallCheck = true;
    installCheckPhase = ''
      runHook preInstallCheck
      export HOME=$TMPDIR
      $out/bin/gltf-transform --version | grep -qx '${cliVersion}'
      ${pkgs.nodejs}/bin/node -e 'require(process.argv[1]); console.log("sharp ok")' \
        $out/lib/node_modules/@gltf-transform/cli/node_modules/sharp
      runHook postInstallCheck
    '';

    meta = {
      description = "glTF 2.0 optimisation CLI (meshopt, Draco, KTX2, WebP, resize)";
      homepage = "https://gltf-transform.dev";
      license = lib.licenses.mit;
      mainProgram = "gltf-transform";
      platforms = [ "x86_64-linux" "aarch64-linux" ];
    };
  };
in
{
  inherit gltfTransform ktxTools;
}
