{
  lib,
  rustPlatform,
  fetchFromGitHub,
  nix-update-script,
  installShellFiles,
}:

rustPlatform.buildRustPackage (finalAttrs: {
  pname = "tgr";
  version = "0.3.0";
  __structuredAttrs = true;

  src = fetchFromGitHub {
    owner = "L-Colombo";
    repo = "tgr";
    tag = "v${finalAttrs.version}";
    hash = "sha256-JTXj/CSKGQxETjOHiuf+UjKAwgiKwyEk0fWrKKuhke8=";
  };

  nativeBuildInputs = [ installShellFiles ];

  postInstall = ''
    installManPage etc/man/tgr.1
    installManPage etc/man/tgr-count.1
    installManPage etc/man/tgr-locate.1
    installManPage etc/man/tgr-refile.1
    installManPage etc/man/tgr-search.1
    installManPage etc/man/tgr-sed.1
    installManPage etc/man/tgr-tags.1

    installShellCompletion etc/shell_comp/{_tgr,tgr.bash}
  '';

  cargoHash = "sha256-z1wr+Z1eVsa0ToIx+fzcA9QQHV4B6qqtVwQQ/LXM6Ds=";

  passthru.updateScript = nix-update-script { };

  meta = {
    description = "";
    homepage = "https://github.com/L-Colombo/tgr";
    license = lib.licenses.mit;
    mainProgram = "tgr";
  };
})
