{
  description = "Blinky — Rust on Raspberry Pi Pico 2W (RP2350)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        config.allowUnfree = true;
      };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        name = "blinky";

        packages = with pkgs; [
          rustup
          probe-rs-tools
          flip-link
          elf2uf2-rs
          cargo-generate
          picotool
          pkg-config
        ];

        shellHook = ''
          echo "🦀 Pico 2W Rust dev shell"
          echo ""
          echo "Next steps:"
          echo "  rustup target add thumbv8m.main-none-eabihf"
          echo "  cargo generate rp-rs/rp235x-project-template"
          echo "  cargo build"
          echo ""
        '';
      };
    };
}
