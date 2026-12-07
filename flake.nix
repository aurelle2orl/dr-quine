{
  description = "42-dr-quine";

  inputs.nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in {
      devShells = forAllSystems (pkgs: {
        c = pkgs.mkShell {
          packages = with pkgs; [ clang clang-tools ];
          shellHook = ''
            zed-clangd() {
              local root="$(git rev-parse --show-toplevel)"
              mkdir -p "$root/.zed"
              printf '%s\n' '{' \
                '  "lsp": {' \
                '    "clangd": {' \
                '      "binary": {' \
                '        "path": "'"$(which clangd)"'",' \
                '        "env": { "PATH": "'"$(dirname "$(which clang)")"':/usr/bin:/bin" },' \
                '        "arguments": ["--query-driver='"$(which clang)"'"]' \
                '      }' \
                '    }' \
                '  }' \
                '}' > "$root/.zed/settings.json"
            }
            zed-clangd
          '';
        };

        rust = pkgs.mkShell { packages = with pkgs; [ rustc cargo ]; };
        asm  = pkgs.mkShell { packages = with pkgs; [ nasm ]; };
      });
    };
}
