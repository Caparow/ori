{
  description = "Ori project ledger daemon";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/c555305170f8bdcc9d420912c04cdf3d6d61d08c";

  inputs.nixpkgs-intel.url = "github:NixOS/nixpkgs/4f20addfa414fa0a4a02818ed93f9f0c755d257b";

  outputs = { self, nixpkgs, nixpkgs-intel }:
    let
      forSystems = nixpkgs.lib.genAttrs [ "aarch64-darwin" "x86_64-darwin" "aarch64-linux" "x86_64-linux" ];
      packagesFor = system: (if system == "x86_64-darwin" then nixpkgs-intel else nixpkgs).legacyPackages.${system};
      model = pkgs: import ./model.nix { inherit pkgs; };
      package = pkgs: pkgs.rustPlatform.buildRustPackage {
        pname = "ori";
        version = "0.1.0";
        src = pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./src ./notices ];
        };
        cargoLock.lockFile = ./Cargo.lock;
        nativeBuildInputs = [ pkgs.makeWrapper pkgs.pkg-config ];
        buildInputs = [ pkgs.openssl pkgs.sqlite ];
        ORI_MODEL_DIR = model pkgs;
        postInstall = ''
          install -Dm644 -t "$out/share/licenses/ori/" notices/*
        '';
        meta.mainProgram = "ori";
      };
    in {
      packages = forSystems (system: let ori = package (packagesFor system); in { inherit ori; default = ori; });
      devShells = forSystems (system: let pkgs = packagesFor system; in {
        default = pkgs.mkShell {
          inputsFrom = [ self.packages.${system}.ori ];
          packages = [ pkgs.cargo pkgs.rustc pkgs.rustfmt pkgs.clippy pkgs.sqlite pkgs.bash pkgs.coreutils pkgs.diffutils pkgs.findutils pkgs.gnugrep
            pkgs.rustc.llvmPackages.llvm (pkgs.python3.withPackages (p: [ p.jsonschema p.rich ])) pkgs.nodejs_24 pkgs.tmux ];
          ORI_MODEL_DIR = model pkgs;
        };
      });
    };
}
