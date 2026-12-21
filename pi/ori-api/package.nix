{ pkgs }:

let
  version = (builtins.fromJSON (builtins.readFile ./package.json)).version;
in
pkgs.runCommand "ori-api-${version}" {
  nativeBuildInputs = [ pkgs.typescript ];
} ''
  cp -R ${./src} src
  cp ${./tsconfig.json} tsconfig.json
  mkdir contract
  cp -R ${../../api/declarations}/. contract/
  cp ${../../api/browser.mjs} contract/index.js
  # npm checks the implementation with Node types. Isolated declarations require no SDK or npm tree.
  printf '%s\n' '{"extends":"./tsconfig.json","compilerOptions":{"types":[]}}' | tee tsconfig.nix.json
  tsc -p tsconfig.nix.json --noCheck
  mkdir "$out"
  cp ${./package.json} "$out/package.json"
  cp -R dist contract "$out/"
''
