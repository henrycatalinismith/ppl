class Ppl < Formula
  desc "Command-line address book"
  homepage "https://henry.catalinismith.se/ppl/"
  url "https://static.crates.io/crates/ppl-cli/ppl-cli-7.1.0.crate"
  sha256 "1d204b064b9995208d76a12064daa374b989753b42ffb1b9cbc0f057f3dff808"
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
