cask "gitkey" do
  version "0.2.0"
  sha256 "95e4470dfa2678be12cb0d77190eb781b13ccf016694c2e20750692061a4814c"

  url "https://github.com/no-vici/gitkey/releases/download/v#{version}/gitkey-#{version}-universal-apple-darwin.dmg"
  name "gitkey"
  desc "Minimal, keyboard-first TUI Git client for Linux and macOS"
  homepage "https://github.com/no-vici/gitkey"

  binary "gitkey"
end
