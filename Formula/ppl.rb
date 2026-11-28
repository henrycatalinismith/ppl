class Ppl < Formula
  desc "Command-line address book"
  homepage "https://henry.catalinismith.se/ppl/"
  url "https://static.crates.io/crates/ppl-cli/ppl-cli-6.0.0.crate"
  sha256 "e0094d385ef1bd8f56ed4d846ada415cc57217bfaddc7fdf1bf98e57757f610b"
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
