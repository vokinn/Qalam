{
  description = "flake for rust projects";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      fenix,
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      toolchain = fenix.packages.${system}.complete.withComponents [
        "cargo"
        "rustc"
        "rust-src"
        "rustfmt"
        "rust-analyzer"
        "clippy"
        "miri"
      ];

      runtimeLibs = with pkgs; [
        wayland
        libxkbcommon
        vulkan-loader
        libGL

        # x11 fallback
        libXcursor
        libXi
        libXrandr
      ];
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          pkgs.cargo
          pkgs.wgsl-analyzer

          toolchain
        ]
        ++ runtimeLibs;

        RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/src";
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
      };
    };
}
