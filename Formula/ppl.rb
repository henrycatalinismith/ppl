class Ppl < Formula
  desc "Command-line address book"
  homepage "https://henry.catalinismith.se/ppl/"
  url "https://static.crates.io/crates/ppl-cli/ppl-cli-6.1.0.crate"
  sha256 "c6e2682bb727f1fc472e118a9e7bbd3b7d6867eaf2a10f26899923728a7aa7df"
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
