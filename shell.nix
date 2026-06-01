# Configure a nix-shell
# Usable on systems that use the nix package manager
let
  # Pin nixpkgs
  # Pinned to the current latest commit made to channel `nixos-25.11`
  pkgs = import (fetchTarball "https://github.com/NixOS/nixpkgs/archive/25f538306313eae3927264466c70d7001dcea1df.tar.gz") {};
in pkgs.mkShell {
  packages = with pkgs.buildPackages; [
    cargo
    rustc
  ];
  # Load bash config
  shellHook = "source ~/.bashrc";
}
