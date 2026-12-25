{
  pkgs,
  ...
}: {
  packages = [pkgs.git];

  languages.rust = {
    channel = "nightly";
    enable = true;
    lsp.enable = true;
  };
}
