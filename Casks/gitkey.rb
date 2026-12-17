cask "gitkey" do
  version "0.1.0"
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"

  url "https://github.com/no-vici/gitkey/releases/download/v#{version}/gitkey-#{version}-universal-apple-darwin.dmg"
  name "gitkey"
  desc "Minimal, keyboard-first TUI Git client for Linux and macOS"
  homepage "https://github.com/no-vici/gitkey"

  binary "gitkey"
end
