class Ppl < Formula
  desc "Command-line address book"
  homepage "https://henry.catalinismith.se/ppl/"
  url "https://static.crates.io/crates/ppl-cli/ppl-cli-5.0.0.crate"
  sha256 "187a6b9f48ca334f258bef5b3a3108e8572796e26320c968378f2e132bf86d39"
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
