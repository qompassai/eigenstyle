# eigenstyle — Eigenstyle voice/style MCP + GUI — reproducible dev environment via Nix flake.
#
# BLOCKED (package build): the GUI crates (wgpu/freetype stack) are not sandbox-built yet. DevShell (fenix, channel 1.99.0 per rust-toolchain.toml) lands now; package build is follow-on work.
# What this flake does provide today: a pinned devShell with the
# toolchain and native inputs the build needs, and a flake check that
# builds that shell. `nix flake check` is the gate; cargo on the host
# remains the build path until the blocker clears.
#
# Estate pins: nixpkgs pinned to the same revision across the estate
# (proven by phlow's flake.lock, 2026-12-02).
{
  description = "eigenstyle — Eigenstyle voice/style MCP + GUI";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
    fenix = {
      url = "github:nix-community/fenix/d30cd5c9c2d376fbecb7cabf999270b62b51dda3";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, fenix }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      # The repo's own rust-toolchain.toml is the toolchain of record;
      # fenix serves exactly it (manifest hash recorded at lock time).
      toolchain = fenix.packages.${system}.fromToolchainFile {
        file = ./rust-toolchain.toml;
        sha256 = "sha256-zm3dyIY2T414ZRR3EhLOvptzG6gta4WZUcawzMUWtqI=";
      };
      devShell = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          pkg-config
          clang
          lld
          toolchain
        ];
        buildInputs = with pkgs; [
          fontconfig
          freetype
          wayland
          libxkbcommon
          vulkan-loader
          udev
          openssl
        ];
      };
    in
    {
      devShells.${system}.default = devShell;

      checks.${system}.devShell = devShell;
    };
}
