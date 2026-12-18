{ pkgs }:
let
  revision = "bf8b056651a2c21b8d2565580b8569da283cab23";
  hashes = {
    "model.safetensors" = "sha256-9l0PMl+q3B4SHDGeL6pBFw0/oH2MiavUjKU1jZoiPeI=";
    "tokenizer.json" = "sha256-5n6AP2JPtNZ96hxzDQbhBn4bFNgw4sIgJWnj7w9wu1A=";
    "config.json" = "sha256-KmrA6aqjVqaKVogHDbePw6Rk/v6F0vBqGQXONxhodVM=";
    "README.md" = "sha256-3o7JG/Y8X0wOIHUcInstBJlT4cq1+NXUQhHFmkR5W90=";
  };
in
pkgs.linkFarm "potion-base-8m-${builtins.substring 0 8 revision}" (
  pkgs.lib.mapAttrsToList (name: hash: {
    inherit name;
    path = pkgs.fetchurl {
      url = "https://huggingface.co/minishlab/potion-base-8M/resolve/${revision}/${name}";
      inherit hash;
    };
  }) hashes
)
