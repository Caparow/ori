{ pkgs, extension ? ./ori }:

let
  packageJson = extension + "/package.json";
  manifest = builtins.fromJSON (builtins.readFile packageJson);
  name = if manifest.name == "ori" then "ori-pi" else manifest.name;
  toolkit = import ./ori-api/package.nix { inherit pkgs; };
in
pkgs.runCommand "${name}-${manifest.version}" {
  nativeBuildInputs = [ pkgs.bun ];
  src = pkgs.lib.sources.sourceByRegex extension [ "[^/]+[.]ts" "ui" "ui/.*" ];
} ''
  mkdir -p node_modules "$out/dist"
  cp -R "$src"/. .
  ln -s ${toolkit} node_modules/ori-api
  bun build index.ts --target=node --format=esm \
    --external @earendil-works/pi-coding-agent --external @earendil-works/pi-tui \
    --outfile "$out/dist/index.js"
  cp ${packageJson} "$out/package.json"
''
