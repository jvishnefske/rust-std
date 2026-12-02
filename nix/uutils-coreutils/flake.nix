{
  description = "uutils/coreutils on x86_64-unknown-linux-none (no libc): one static multicall binary";

  # nix build ./nix/uutils-coreutils    (from the rust-std checkout)
  # result/bin/coreutils, and a symlink to it for each utility

  inputs = {
    # this checkout: rt's C functions are what uutils links against
    rust-std.url = "path:../..";
    linux-none-pkgs = {
      url = "github:jvishnefske/linux-none-pkgs";
      inputs.rust-std.follows = "rust-std";
    };
    nixpkgs.follows = "rust-std/nixpkgs";
  };

  outputs = { self, nixpkgs, rust-std, linux-none-pkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      inherit (linux-none-pkgs.lib) buildLinuxNone;
      inherit (rust-std.packages.${system}) xtask;

      # nixpkgs' uutils-coreutils (its source and vendored crates)
      coreutils = (buildLinuxNone pkgs.uutils-coreutils {
        # feat_os_unix without stdbuf, as upstream builds for musl: stdbuf
        # works by LD_PRELOADing a cdylib, and these binaries are static.
        # chcon and runcon (SELinux) need libselinux.
        extraCargoFlags = [ "--features" "feat_Tier1,feat_require_unix_musl,feat_require_unix_utmpx" ];
      }).overrideAttrs (o: {
        # uucore picks libc's musl or glibc definitions (statfs's f_type, ...)
        # by target_env; linux-none's are musl's. buildLinuxNone does this
        # for vendored crates, but uucore is in the package's own workspace.
        nativeBuildInputs = o.nativeBuildInputs ++ [ xtask ];
        postPatch = "xtask musl-cfg .";
        # the multicall binary picks the utility by argv[0]
        postInstall = ''
          for u in $($out/bin/coreutils --list); do
            [ "$u" = "[" ] || ln -s coreutils $out/bin/$u
          done
        '';
      });
    in
    {
      packages.${system}.default = coreutils;

      # a static, non-PIE executable with no undefined symbols, that works
      checks.${system}.default = pkgs.runCommand "uutils-coreutils-linux-none-check" { nativeBuildInputs = [ pkgs.binutils ]; } ''
        f=${coreutils}/bin/coreutils
        readelf -hW $f | grep -q "Type: *EXEC"
        ! readelf -lW $f | grep -qE "INTERP|DYNAMIC"
        [ -z "$(nm -u $f | grep -v ' w ')" ]
        export PATH=${coreutils}/bin
        mkdir $TMPDIR/w && cd $TMPDIR/w
        set -ex
        [ "$(echo hello | tr a-z A-Z)" = HELLO ]
        [ "$(printf 'b\na\n' | sort | paste -sd,)" = a,b ]
        [ "$(seq 3 | wc -l)" = 3 ]
        mkdir -p d/e && echo x > d/e/f && cp -r d c && [ "$(cat c/e/f)" = x ]
        chmod 600 c/e/f && [ "$(stat -c %a c/e/f)" = 600 ]
        [ "$(printf x | sha256sum | cut -c1-8)" = 2d711642 ]
        [ "$(date -u -d @0 +%Y)" = 1970 ]
        df . > /dev/null && du -s d > /dev/null
        timeout 1 sleep 5 || [ $? = 124 ]
        rm -r c d && [ -z "$(ls)" ]
        touch $out
      '';
    };
}
