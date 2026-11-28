task :features => [:disable_config] do
  sh "bundle exec cucumber --publish-quiet"
end

task :disable_config do
  pplconfig = File.expand_path("~/.pplconfig")
  bkpconfig = File.expand_path("~/.pplconfig.bkp")
  if File.exist? pplconfig
    FileUtils.mv pplconfig, bkpconfig
  end
  at_exit { Rake::Task["enable_config"].invoke }
end

task :enable_config do
  pplconfig = File.expand_path("~/.pplconfig")
  bkpconfig = File.expand_path("~/.pplconfig.bkp")
  if File.exist? bkpconfig
    FileUtils.mv bkpconfig, pplconfig
  end
end

task :feature, :feature_name do |task, params|
  Rake::Task["disable_config"].invoke
  sh "bundle exec cucumber features/#{params[:feature_name]}.feature"
  Rake::Task["enable_config"].invoke
end

task :release, :version do |task, params|
  require "digest"
  require "open-uri"

  version = params[:version].to_s.delete_prefix("v")
  abort "usage: rake release[X.Y.Z]" unless version.match?(/\A\d+\.\d+\.\d+\z/)
  abort "working tree not clean" unless `git status --porcelain`.empty?
  abort "not on main" unless `git rev-parse --abbrev-ref HEAD`.strip == "main"

  cargo = File.read("Cargo.toml")
  File.write("Cargo.toml", cargo.sub(/^version = ".*"$/, %(version = "#{version}")))
  sh "cargo check --quiet"
  sh "cargo test"
  Rake::Task["features"].invoke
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
end

