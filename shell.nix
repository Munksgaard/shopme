{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    # Backend
    rustc
    cargo
    sqlite

    # Frontend
    nodejs_22
    nodePackages.npm

    # Development
    rust-analyzer
    clippy
    rustfmt
  ];

  shellHook = ''
    echo "ShopMe development environment"
    echo ""
    echo "Backend:"
    echo "  cd backend && cargo run"
    echo ""
    echo "Frontend:"
    echo "  cd frontend && npm install && npm run dev"
    echo ""
  '';
}
