# A fixup that repairs what the generator could not read, and stale HEADs.
. "$(dirname "$0")/lib.sh"; . "$(dirname "$0")/proj.sh"
proj fold-repair; cl core-lib '- New features, patch: beta adds.
Oops a line.
' >lib/CHANGELOG.md; ci -m "Add beta"; echo k>k; ci -m other; cl core-lib '- New features, patch: beta adds.
' >lib/CHANGELOG.md; g "fixup! Add beta"; h squash-scattered --fixups --base main
git switch -qc r; GIT_SEQUENCE_EDITOR=true GIT_EDITOR=true git rebase -q -i --autosquash main; echo "git rebase --autosquash exit $?: $(git log --format=%s main.. | tr '\n' ' ')"; $K commits main..HEAD | tail -1
proj heading-repair; mkdir -p docs/design; printf '# Choices\n\nIntro.\n\n## One decision `subject:one`\n\nText.\n\n### H\n\nText.\n\n=======\n' >docs/design/choices.md; ci -m "Add a subject"; echo k>k; ci -m other;  printf '# Choices\n\nIntro.\n\n## One decision `subject:one`\n\nText.\n\n### H\n\nText.\n' >docs/design/choices.md; ci -m "fixup! Add a subject"; h squash-scattered --fixups --base main | cut -c1-600
