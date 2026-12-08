{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  packages = with pkgs; [
    cargo-aoc
    cargo
    rustc
    rustfmt
    clippy
    rust-analyzer
  ];

  # lets rust-analyzer find the std sources
  RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
}