task :release, :version do |task, params|
  require "digest"
  require "open-uri"

  version = params[:version].to_s.delete_prefix("v")
  abort "usage: rake release[X.Y.Z]" unless version.match?(/\A\d+\.\d+\.\d+\z/)
  abort "working tree not clean" unless `git status --porcelain`.empty?
  abort "not on main" unless `git rev-parse --abbrev-ref HEAD`.strip == "main"
  abort "gh not authenticated" unless system("gh auth status", out: File::NULL, err: File::NULL)

  post = Dir["docs/_posts/*-#{version}.md"].first
  abort "no changelog post for #{version} in docs/_posts" unless post
  _, front_matter, body = File.read(post).split(/^---$/, 3)
  summary = front_matter[/^summary: (.*)$/, 1]
  notes = body.strip.gsub("](/", "](https://henry.catalinismith.se/ppl/")

  cargo = File.read("Cargo.toml")
  File.write("Cargo.toml", cargo.sub(/^version = ".*"$/, %(version = "#{version}")))
  sh "cargo check --quiet"
  sh "cargo test"
  sh "git commit -m v#{version} Cargo.toml Cargo.lock"

  sh "cargo publish"

  url = "https://static.crates.io/crates/ppl-cli/ppl-cli-#{version}.crate"
  sha256 = Digest::SHA256.hexdigest(URI.open(url, &:read))
  formula = File.read("Formula/ppl.rb")
    .sub(/^  url ".*"$/, %(  url "#{url}"))
    .sub(/^  sha256 ".*"$/, %(  sha256 "#{sha256}"))
  File.write("Formula/ppl.rb", formula)
  sh "git commit -m 'Formula v#{version}' Formula/ppl.rb"

  sh "git tag v#{version}"
  sh "git push origin main v#{version}"

  IO.popen(["gh", "release", "create", "v#{version}", "--verify-tag",
            "--title", "#{version}: #{summary}", "--notes-file", "-"], "w") { |io| io.write(notes) }
  abort "gh release create failed" unless $?.success?
end

