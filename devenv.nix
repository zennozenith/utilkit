{
  pkgs,
  lib,
  ...
}: {
  # devenv owns the *environment* (toolchain, packages, env vars).
  # All day-to-day commands live in the justfile; run `just` to list them.

  languages.rust = {
    enable = true;
    toolchainFile = ./rust-toolchain.toml;
    # version = "1.100.0"; # or "latest"
    mold.enable = true;
  };

  packages = with pkgs; [
    # task running / watching
    just
    watchexec
    bacon

    # rust tooling
    cargo-nextest
    cargo-update

    # native deps
    openssl
    pkg-config
  ];

  env = {
    LD_LIBRARY_PATH = lib.makeLibraryPath [pkgs.zlib];
  };

  # git-hooks.hooks = {
  #   rustfmt.enable = true;
  #   clippy.enable = true;
  # };

  enterShell = ''
    echo "Run 'just' to list tasks. Crates ready to update: 'cargo update -n'"
  '';

  # See full reference at https://devenv.sh/reference/options/
}
