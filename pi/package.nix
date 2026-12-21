{ pkgs }:

let
  manifest = builtins.fromJSON (builtins.readFile ./ori/package.json);
  toolkit = import ./ori-api/package.nix { inherit pkgs; };
in
pkgs.runCommand "ori-pi-${manifest.version}" {
  nativeBuildInputs = [ pkgs.bun ];
  src = pkgs.lib.fileset.toSource {
    root = ./ori;
    fileset = pkgs.lib.fileset.unions [
      ./ori/index.ts ./ori/journal.ts ./ori/wake.ts ./ori/watches.ts ./ori/ui
    ];
  };
} ''
  mkdir -p node_modules "$out/dist"
  cp -R "$src"/. .
  ln -s ${toolkit} node_modules/ori-api
  bun build index.ts --target=node --format=esm \
    --external @earendil-works/pi-coding-agent --external @earendil-works/pi-tui \
    --outfile "$out/dist/index.js"
  cp ${./ori/package.json} "$out/package.json"
''
