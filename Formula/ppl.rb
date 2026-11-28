class Ppl < Formula
  desc "Command-line address book"
  homepage "https://henry.catalinismith.se/ppl/"
  url "https://static.crates.io/crates/ppl-cli/ppl-cli-6.2.0.crate"
  sha256 "b787e40f10d8a92bcaaf583eb6bb0af2deee9b67f2c0cf957fc6132feb974595"
  license "MIT"
  head "https://github.com/henrycatalinismith/ppl.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
    bash_completion.install "completions/bash" => "ppl"
    zsh_completion.install "completions/zsh" => "_ppl"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/ppl version")
  end
end
