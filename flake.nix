{
  description = "Ori project ledger daemon";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/c555305170f8bdcc9d420912c04cdf3d6d61d08c";

  inputs.nixpkgs-intel.url = "github:NixOS/nixpkgs/4f20addfa414fa0a4a02818ed93f9f0c755d257b";

  inputs.crane.url = "github:ipetkov/crane/v0.24.0";
  inputs.mudyla.url = "github:7mind/mudyla/v0.6.1";
  inputs.mudyla.inputs.nixpkgs.follows = "nixpkgs";
  inputs.baboon.url = "github:7mind/baboon/v0.0.200";
  inputs.baboon.inputs.nixpkgs.follows = "nixpkgs";
  inputs.baboon.inputs.mudyla.follows = "mudyla";
  inputs.baboon.inputs.flake-utils.follows = "mudyla/flake-utils";

  outputs = { self, nixpkgs, nixpkgs-intel, crane, baboon, mudyla }:
    let
      forSystems = nixpkgs.lib.genAttrs [ "aarch64-darwin" "x86_64-darwin" "aarch64-linux" "x86_64-linux" ];
      packagesFor = system: (if system == "x86_64-darwin" then nixpkgs-intel else nixpkgs).legacyPackages.${system};
      model = pkgs: import ./model.nix { inherit pkgs; };
      package = pkgs:
        let
          craneLib = crane.mkLib pkgs;
          commonArgs = {
            src = pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./src ./api/Cargo.toml ./api/lib.rs ./api/openapi ./api/rust ./api/browser.mjs ./models ./notices ./tests/fixtures ];
            };
            strictDeps = true;
            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = [ pkgs.sqlite ];
          };
        in craneLib.buildPackage (commonArgs // {
          cargoArtifacts = craneLib.buildDepsOnly commonArgs;
          env.TZDIR = "${pkgs.tzdata}/share/zoneinfo";
          ORI_MODEL_DIR = model pkgs;
          postInstall = ''
            install -Dm644 -t "$out/share/licenses/ori/" notices/*
          '';
          meta.mainProgram = "ori";
        });
    in {
      lib.ponyExtensions = import ./pi/pony-extensions.nix { inherit packagesFor; inherit (self) packages; };
      packages = forSystems (system: let pkgs = packagesFor system; in rec {
        ori = package pkgs;
        default = ori;
        ori-api = import ./pi/ori-api/package.nix { inherit pkgs; };
        ori-pi = import ./pi/package.nix { inherit pkgs; };
        ori-pony-inbox = import ./pi/package.nix { inherit pkgs; extension = ./pi/ori-pony-inbox; };
        ori-pony-cuckoo = import ./pi/package.nix { inherit pkgs; extension = ./pi/ori-pony-cuckoo; };
        ori-pony-campaign = import ./pi/package.nix { inherit pkgs; extension = ./pi/ori-pony-campaign; };
      });
      devShells = forSystems (system: let pkgs = packagesFor system; in {
        default = pkgs.mkShell {
          inputsFrom = [ self.packages.${system}.ori ];
          packages = [ pkgs.cargo pkgs.rustc pkgs.rustfmt pkgs.clippy pkgs.sqlite pkgs.bash pkgs.coreutils pkgs.diffutils pkgs.findutils pkgs.gnugrep
            pkgs.rustc.llvmPackages.llvm (pkgs.python3.withPackages (p: [ p.jsonschema p.markdown-it-py p.pydantic p.rich ])) pkgs.nodejs_24 pkgs.tmux
            pkgs.typescript pkgs.bun pkgs.git baboon.packages.${system}.default mudyla.packages.${system}.default ]
            ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.procps ];
          shellHook = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isDarwin ''
            export PATH="$PATH:/bin:/usr/sbin"
          '';
          ORI_MODEL_DIR = model pkgs;
        };
      });
    };
}
