# Source this. `repo NAME` makes a trial project of its own and enters it; every pool command is guarded.
S=/home/teo/dev/knowledge-architect/.knowledge-architect/worktrees/scratch/20261223-230614-2/pool-today
export GIT_CONFIG_GLOBAL=$S/gitconfig GIT_CONFIG_NOSYSTEM=1
printf '[user]\nname=t\nemail=t@example.invalid\n[init]\ndefaultBranch=main\n[protocol "file"]\nallow=always\n' > $GIT_CONFIG_GLOBAL
K=$S/bin/klarch
W() { # refuse to touch any repository that is not a trial
  c=$(git rev-parse --path-format=absolute --git-common-dir) || return 9
  case $c in $S/exp/*) ;; *) echo "GUARD: $c"; return 9;; esac
  $K worktree "$@" 2>&1 | sed "s#$S/exp/##g; s/[0-9]\{8\}-[0-9]\{6\}/<ID>/g; s/[0-9]*-[0-9]*-[0-9]* [0-9:]* UTC/<T>/g"
  return ${PIPESTATUS[0]}
}
repo() {
  R=$S/exp/$1; rm -rf "$R"; mkdir -p "$R" && cd "$R" || return 1
  git init -q; test "$(git rev-parse --show-toplevel)" = "$R" || { echo BAD; return 1; }
  printf '/target/\n/.knowledge-architect/worktrees/\n' > .gitignore
  printf '[project]\nname = "trial"\nhandbook = "v1"\nchecker-version = "0.12.0"\ncomponents = []\n[walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n' > knowledge-architect.toml
  mkdir src; echo 'fn main(){println!("hi");}' > src/main.rs; printf '[package]\nname="trial"\nversion="0.1.0"\nedition="2021"\n[workspace]\n' > Cargo.toml
  git add -A; git commit -qm one; }
id() { ls -t .git/klarch/takes | head -1; }
last() { basename "$(ls -d .git/klarch/takes/* | sort | tail -1)"; }
say() { echo; echo "### $*"; }
