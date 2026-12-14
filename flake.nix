{
  description = "Ambiente de desenvolvimento Rust";

  inputs = {
    # Branch estável 26.11 (alternativa: "github:NixOS/nixpkgs/nixos-26.05")
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
  };

  outputs = { self, nixpkgs }:
    let
      supportedSystems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems = nixpkgs.lib.genAttrs supportedSystems;
    in
    {
      devShells = forAllSystems (system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              # Toolchain base (no Nix, o cargo não inclui o rustc por padrão)
              cargo
              rustc

              # Ferramentas companheiras
              bacon
              cargo-nextest
              just

              # Opcionais úteis (descomente se precisar):
              # clippy
              # rustfmt
              # rust-analyzer
            ];
          };
        });
    };
}
