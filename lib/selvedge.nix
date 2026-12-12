# lib/selvedge.nix
#
# Builds only the `selvedge` binary (package `selvedge`, crates/selvedge, from the
# DreamLab-AI/selvedge v0.1.1 tag) and puts it on PATH in the image. Why: it records,
# verifies, compares and declares patches over GGUF and safetensors model files
# (manifests, diffs, ledger), which the selvedge skill drives. Published on crates.io as
# selvedge 0.1.1. Pure-Rust closure, no native inputs (no git dependencies in the lock).
#
# Same shape as lib/sealmap.nix: fetchFromGitHub at the tag, with the tag's lockfile
# vendored in lib/lockfiles so evaluation never reads from the fetched tree.
#
# Pinned: v0.1.1, commit bdac89ed31a3cadd1fad16e61d0d2bed8f525426 (the commit the tag
# resolves to on GitHub, read 2026-12-12).
#
# HASH PROVENANCE: computed without a Nix evaluator by scripts/nar-hash.py over
# codeload.github.com/DreamLab-AI/selvedge/tar.gz/<rev> (the repository has no
# export-ignore/export-subst in .gitattributes and no submodules). The same procedure
# reproduces lib/sealmap.nix's checked-in hash exactly. It is still unbuilt: if the first
# image build reports a hash mismatch, the build prints the correct value; replace it.
#
# To bump: move `version`/`rev` to the new tag's commit, refresh `hash` with
#   scripts/nar-hash.py https://codeload.github.com/DreamLab-AI/selvedge/tar.gz/<rev>
# and copy that commit's Cargo.lock to lib/lockfiles/selvedge-<version>.Cargo.lock.
#
# Licence: MIT OR Apache-2.0.

{ lib, pkgs }:

let
  version = "0.1.1";
in
pkgs.rustPlatform.buildRustPackage {
  pname = "selvedge";
  inherit version;

  src = pkgs.fetchFromGitHub {
    owner = "DreamLab-AI";
    repo  = "selvedge";
    rev   = "v${version}"; # commit bdac89ed31a3cadd1fad16e61d0d2bed8f525426
    hash  = "sha256-Ki9nBFQ8fBWoGhfKLywwny6pUqpgNNX87USKq7t/B54=";
  };

  # Byte-identical to Cargo.lock at the tag; needs no hash.
  cargoLock.lockFile = ./lockfiles/selvedge-${version}.Cargo.lock;

  # Build and install only the CLI package, not the workspace's library crates.
  cargoBuildFlags = [ "-p" "selvedge" ];
  cargoTestFlags  = [ "-p" "selvedge" ];

  # Upstream runs its suite at the tag (its tests read testdata/ and docs/ from the
  # repository root); the image only needs the binary.
  doCheck = false;

  meta = with lib; {
    description = "Record, verify, compare, patch, review and measure GGUF and safetensors model files";
    homepage    = "https://github.com/DreamLab-AI/selvedge";
    license     = with licenses; [ mit asl20 ];
    mainProgram = "selvedge";
    platforms   = platforms.linux;
  };
}
