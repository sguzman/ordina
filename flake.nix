{
  description = "Ordina headless simulation development";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/release-26.11";
  outputs = { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      rust = pkgs.rustPackages_1_99;
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = [ rust.rustc rust.cargo rust.rustfmt rust.clippy pkgs.bash pkgs.coreutils ];
      };
    };
}
