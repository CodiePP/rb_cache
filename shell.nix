with import <nixpkgs> {};

stdenv.mkDerivation rec {
    name = "env";

    #src = ./.;

    # Customizable development requirements
    nativeBuildInputs = [
        rustup
        curl
        git
        gnused
        gettext
        texinfo
    ];

    buildInputs = [
        openssl
        zlib
        zstd
    ];

    shellHook = ''
      echo 'nixified environment'
      if [ `uname -s` = "Darwin" ]; then
        export SED=gsed
      else
        export SED=sed
      fi
    '';

}
