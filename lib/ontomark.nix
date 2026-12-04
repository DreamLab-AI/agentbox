# lib/ontomark.nix
#
# `ontomark` — the released shared-ontology CLI (DreamLab-AI/ontomark), baked
# beside `vault` as the first step of ADR-2136 (pin the shared toolchain) and
# the Agentbox half of Ontomark ADR-OM-005 (one producer).
#
# Why a release binary rather than a Rust build
# ----------------------------------------------
# Ontomark publishes a static musl binary per release with a sha256 beside it.
# Fetching that by digest is content-addressed exactly as a flake input is, and
# it is the same artefact visionGraph's publish pipeline and the Loom host run,
# so the agentbox cannot drift from the estate's producer by building its own.
# A Nix `buildRustPackage` would re-derive the binary from source and add the
# toolchain to the closure for no reproducibility gain.
#
# Division with `vault` (lib/vault.nix)
# -------------------------------------
# From 0.3.0 `ontomark` carries validate, gate, conflicts, build, repair,
# migrate AND the corpus verbs find, retrieve, tree, edit, create and apply,
# ported from VisionClaw's `vault` byte-for-byte (Ontomark ADR-OM-007). `vault`
# keeps only `propose` and its Nostr transport, so both stay baked and the
# ontology-augment skill routes every read verb to `ontomark`, falling back to
# `vault` only on an image built before this pin. 0.3.0 reads the flat
# visionGraph vaults (pages at the vault root); 0.2.x cannot. 0.4.0 also runs
# on any plain Obsidian vault (Ontomark ADR-OM-008) and is `cargo install ontomark`.
# 0.5.0 adds the estate's Supply Chains and Logistics domain (domain 8,
# categories 53-67; visionGraph ADR-VG-008); older pins report its pages as
# uncategorised.
#
# 0.6.0 adds opt-in derivation certificates; default corpus output is unchanged.
#
# 0.6.1 applies one CommonMark fence rule everywhere: lines such as ```` ```prose``` ````
# no longer open a fence, so `repair bodies --check` agrees with visionGraph CI.
#
# 0.7.0 adds `ontomark ingest` (external sources to a `vault propose` bundle);
# the build path is unchanged, ontomark-compile stays 0.6.1.
# 0.8.0 adds field-level certification, `ontomark ground` question coverage and
# the generated context/v2.jsonld (ADR-OM-012; agentbox via VisionFlow ADR-2023).
#
# 0.9.0 adds content-bound review freshness and separate build provenance.
#
# 0.10.0 reads vocabulary 3 (principal and instrument stamps, typed sources,
# visibility, the review lifecycle), adds `ontomark migrate` m0002 and the
# `ontomark memory` write commands (ADR-OM-014). A vocabulary 2 vault validates
# as it did under 0.9.0. The podcast writers (ADR-2222) call this binary.
#
# 0.11.0 declares page-less is-a parents as owl:Class and emits data/ontology-dl.ttl.
# 0.12.0 adds the DEPENDENCY_CYCLE conflict: a requires / depends-on cycle of any
# length is a blocking `ontomark conflicts` finding (both properties are
# transitive, so a cycle stalls ELK and HermiT).
# 0.13.0 withdraws data/ontology-dl.ttl (one ontology output).
# 0.14.0 reads the optional `working_private_store` vocabulary key: with `git`,
# `visibility: private` is accepted and is the default for new working pages
# (ADR-VG-012 §5 as amended 2026-12-01).
# 0.15.0 moves the temporal terms to memory-ontology's
# `https://w3id.org/agent-memory/temporal#` namespace (contract
# estate-temporal-v3), builds context/v5.jsonld in place of v4, and puts
# vc:validFrom / vc:validUntil on published classes (ADR-2229).
#
# Repinning
# ---------
# Change `version`, `sha256` (from the release's .sha256 asset) and nothing else.
# The asset name keeps the `-linux-gnu` suffix the first release used; the
# binary itself is static-pie and runs on glibc and Nix hosts alike.

{ lib, pkgs, jev ? false, version ? "0.15.0"
, hash ? "sha256-BR0K1s4hXeXpCfWf39QPIcfyxeKHw60kj1xK6jA5eHs=" }:

# The release binary is built without the Jev feature. Build the same v0.15.0 source
# with `jev` only for the enabled suggestion consumer; off retains the release bytes.
if jev then pkgs.rustPlatform.buildRustPackage {
  pname = "ontomark";
  inherit version;
  src = pkgs.fetchFromGitHub {
    owner = "DreamLab-AI";
    repo = "ontomark";
    rev = "a623b64f7b417b0af18221c1e8e96ea8b98c5f88"; # v0.15.0
    hash = "sha256-k80GjCfiaMIz/gTpmOGMJpjLLRHikQtxto5ViLsZxLE=";
  };
  cargoLock.lockFile = ./lockfiles/ontomark-a623b64f.Cargo.lock;
  buildAndTestSubdir = "crates/ontomark-cli";
  buildFeatures = [ "jev" ];
  nativeBuildInputs = [ pkgs.pkg-config ];
  buildInputs = [ pkgs.openssl ];
  doCheck = true;
  meta = with lib; {
    description = "Ontomark CLI with typed-decision suggestions (System One, ADR-2139)";
    homepage = "https://github.com/DreamLab-AI/ontomark";
    license = [ licenses.mit licenses.asl20 ];
    mainProgram = "ontomark";
    platforms = platforms.linux;
  };
} else pkgs.stdenvNoCC.mkDerivation {
  pname = "ontomark";
  inherit version;

  src = pkgs.fetchurl {
    url = "https://github.com/DreamLab-AI/ontomark/releases/download/v${version}/ontomark-x86_64-unknown-linux-gnu";
    inherit hash;
  };

  dontUnpack = true;
  dontBuild = true;
  dontStrip = true;

  installPhase = ''
    install -Dm755 "$src" "$out/bin/ontomark"
  '';

  doInstallCheck = true;
  installCheckPhase = ''
    "$out/bin/ontomark" --version | grep -qx "ontomark ${version}"
  '';

  meta = with lib; {
    description =
      "ontomark — the shared-ontology CLI: validate, gate, conflicts and the corpus build (public and machine scopes), released by DreamLab-AI/ontomark";
    homepage = "https://github.com/DreamLab-AI/ontomark";
    license = with licenses; [ mit asl20 ];
    mainProgram = "ontomark";
    platforms = [ "x86_64-linux" ];
  };
}
