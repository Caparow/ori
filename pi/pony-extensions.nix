{ packagesFor, packages }:
{ system, extensions, inbox ? false, cuckoo ? false, campaign ? false }:

let
  pkgs = packagesFor system;
  inherit (pkgs) lib;
  directory = entry: lib.removeSuffix "/index.ts" (lib.removeSuffix "/" entry);
  hosts = name: builtins.filter (entry:
    builtins.isString entry && lib.hasPrefix "/" entry
    && lib.hasSuffix "/ponygirls-${name}" (directory entry)
  ) extensions;
  adapter = name: "${packages.${system}."ori-pony-${name}"}/dist/index.js";
  absent = name:
    lib.assertMsg (!(builtins.elem (adapter name) extensions))
      "ori-pony-${name} already appears in the extension list";
  unique = name:
    lib.assertMsg (builtins.length (hosts name) == 1)
      "ori-pony-${name} requires exactly one absolute ponygirls-${name} directory or index.ts entry"
    && absent name;
in
assert !inbox || unique "inbox";
assert !cuckoo || unique "cuckoo";
assert !campaign || absent "campaign";
extensions
++ lib.optional inbox (adapter "inbox")
++ lib.optional cuckoo (adapter "cuckoo")
++ lib.optional campaign (adapter "campaign")
