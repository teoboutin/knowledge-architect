//! The arguments of `transcript`, per `design@cli@arguments-parse-through-clap`. Its logic is
//! `knowledge_architect_transcript::transcript`.

use clap::{Args, Subcommand};

use knowledge_architect_transcript::{ListOptions, SearchOptions, ShowFrom, ShowOptions, ShowTo};

/// The arguments of `transcript`.
#[derive(Args)]
pub struct TranscriptArgs {
    /// Which of the verbs to run, with its own arguments.
    #[command(subcommand)]
    pub verb: TranscriptVerb,
}

/// The verbs of `transcript`.
#[derive(Subcommand)]
pub enum TranscriptVerb {
    /// The project's sessions, one row each, the most recently active first, 20 unless told
    /// otherwise.
    List(TranscriptListArgs),
    /// One session's kept lines, in file order, each with its line number and its label.
    Show(TranscriptShowArgs),
    /// Every kept line whose text matches a regular expression, one line each.
    Search(TranscriptSearchArgs),
}

/// The arguments of `transcript list`.
#[derive(Args)]
pub struct TranscriptListArgs {
    /// Keep a session with a line naming this git branch or a directory inside one of the
    /// branch's feature worktrees.
    #[arg(long, value_name = "BRANCH")]
    pub branch: Option<String>,
    /// Keep a session holding a line the owner typed whose text contains TEXT, with its upper and
    /// lower case. An answer in a dialog is found by `search --role owner-answer`.
    #[arg(long, value_name = "TEXT")]
    pub containing: Option<String>,
    /// Keep a session whose last line is on or after DATE, `YYYY-MM-DD`, in UTC.
    #[arg(long, value_name = "DATE", value_parser = since)]
    pub since: Option<String>,
    /// Keep a session whose last line is before DATE, `YYYY-MM-DD`, in UTC.
    #[arg(long, value_name = "DATE", value_parser = since)]
    pub before: Option<String>,
    /// Print at most N of the sessions kept, or `all`.
    #[arg(long, value_name = "N", default_value = "20", value_parser = limit)]
    pub limit: TranscriptLimit,
    /// List the sessions without a message from the owner too, such as runs an agent started.
    #[arg(long)]
    pub agent_runs: bool,
    /// Read the sessions of every project, not only this one's. Finds those from before the project
    /// moved too.
    #[arg(long)]
    pub all_projects: bool,
    /// One JSON object per line, the header first, in a form that is internal.
    #[arg(long)]
    pub json: bool,
}

/// The arguments of `transcript show`.
#[derive(Args)]
pub struct TranscriptShowArgs {
    /// A handle from list or a unique session id prefix. Qualify a collision
    /// with claude: or codex:. SESSION/AGENT, as search --subagents prints it, shows one agent.
    #[arg(value_name = "SESSION")]
    pub session: String,
    /// Start at the first line the owner typed whose text contains TEXT.
    #[arg(long, value_name = "TEXT", conflicts_with = "from_line")]
    pub from: Option<String>,
    /// Start at the first kept line of the session's own file whose number, as `show` and `search`
    /// print it, is N or above; a subagent's lines are numbered in their own file.
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(usize))]
    pub from_line: Option<usize>,
    /// End after the first line the owner typed, after the first line printed, whose text contains
    /// TEXT.
    #[arg(long, value_name = "TEXT", conflicts_with = "to_line")]
    pub to: Option<String>,
    /// End after the last kept line of the session's own file whose number, as `show` and `search`
    /// print it, is N or below; the subagents' lines print after the session's end.
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(usize))]
    pub to_line: Option<usize>,
    /// Print each attached subagent file after the session, whole.
    #[arg(long)]
    pub subagents: bool,
    /// Keep tool calls and tool results.
    #[arg(long)]
    pub tools: bool,
    /// Read the exchange between the owner and the agent. Leave out texts the harness or another
    /// agent inserted, and count them and the tool lines at the end. A line of uncertain author
    /// stays. A plan the owner approved or their refusal of a call is a tool line.
    #[arg(long)]
    pub conversation: bool,
    /// Print injected and tool texts whole.
    #[arg(long)]
    pub full: bool,
    /// Resolve SESSION among the sessions of every project.
    #[arg(long)]
    pub all_projects: bool,
    /// One JSON object per line, the header first, in a form that is internal.
    #[arg(long)]
    pub json: bool,
    /// Replace the machine's private data in everything printed: the project's roots; under
    /// `paths-outside-project = true` in the user-level file `redact.toml`, every other path; the
    /// home directory; other users' homes; the user name as a whole path segment, the last one
    /// included; the e-mail addresses; the terms of `redact.toml`; and the hostname. Names of people
    /// and projects, the user name outside a path, tokens and keys stay, and `--tools` prints many.
    /// Read the result before you publish it.
    // Named `--redact`, not `--anonymize`: the output can still name the owner, by a GitHub login
    // in a repository's address, which the user row replaces only where it equals the local user
    // name as a whole path segment, or by a person's name git prints beside an address, which no
    // row replaces unless listed as a term; `--anonymize` would promise a result it does not give.
    #[arg(long)]
    pub redact: bool,
}

/// The arguments of `transcript search`.
#[derive(Args)]
pub struct TranscriptSearchArgs {
    /// A regular expression, in the syntax of the `regex` crate. `(?i)` in front ignores case.
    #[arg(value_name = "REGEX", value_parser = pattern)]
    pub pattern: String,
    /// Keep lines of this role, repeatable: owner, owner-answer, owner-queued, owner-command,
    /// owner-interrupt, owner-shell, agent, dispatch, injected, tool, unattributed, unlabelled; `tool` keeps the
    /// tool lines without `--tools`.
    #[arg(
        long = "role",
        value_name = "ROLE",
        value_parser = clap::builder::PossibleValuesParser::new(knowledge_architect_transcript::ROLES)
    )]
    pub roles: Vec<String>,
    /// Keep the calls of this tool and their results.
    #[arg(long, value_name = "NAME")]
    pub tool: Option<String>,
    /// Search tool calls and tool results too.
    #[arg(long)]
    pub tools: bool,
    /// Search only this session, a handle from list or a unique session id prefix, as `show` takes
    /// it. SESSION/AGENT searches one agent.
    #[arg(long, value_name = "SESSION", conflicts_with_all = ["branch", "since"])]
    pub session: Option<String>,
    /// Search only the sessions with a line naming this git branch or a directory inside
    /// one of the branch's feature worktrees.
    #[arg(long, value_name = "BRANCH")]
    pub branch: Option<String>,
    /// Search only the sessions whose last line is on or after DATE, `YYYY-MM-DD`, in UTC.
    #[arg(long, value_name = "DATE", value_parser = since)]
    pub since: Option<String>,
    /// Search the sessions of every project, not only this one's.
    #[arg(long)]
    pub all_projects: bool,
    /// Search the attached subagent files too.
    #[arg(long)]
    pub subagents: bool,
    /// One JSON object per line, the header first, in a form that is internal.
    #[arg(long)]
    pub json: bool,
}

/// A date of `--since`, checked by the transcript crate's rule while parsing, per
/// `design@knowledge-architect@a-value-alone-is-checked-while-parsing`.
fn since(value: &str) -> Result<String, String> {
    knowledge_architect_transcript::check_since(value).map(|()| value.to_string())
}

/// How many sessions `list` prints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranscriptLimit(pub Option<usize>);

/// `all`, or a count of one or more: nothing asked for would read as nothing found.
fn limit(value: &str) -> Result<TranscriptLimit, String> {
    if value == "all" {
        return Ok(TranscriptLimit(None));
    }
    match value.parse::<usize>() {
        Ok(n) if n > 0 => Ok(TranscriptLimit(Some(n))),
        _ => Err("give a number of sessions, one or more, or `all`".to_string()),
    }
}

/// The pattern of `search`, checked by the transcript crate's rule while parsing, per
/// `design@knowledge-architect@a-value-alone-is-checked-while-parsing`.
fn pattern(value: &str) -> Result<String, String> {
    knowledge_architect_transcript::check_pattern(value).map(|()| value.to_string())
}

impl From<TranscriptVerb> for knowledge_architect_transcript::TranscriptVerb {
    fn from(verb: TranscriptVerb) -> Self {
        match verb {
            TranscriptVerb::List(a) => Self::List(ListOptions {
                branch: a.branch,
                branch_worktrees: Vec::new(),
                containing: a.containing,
                since: a.since,
                before: a.before,
                limit: a.limit.0,
                agent_runs: a.agent_runs,
                all_projects: a.all_projects,
                json: a.json,
            }),
            TranscriptVerb::Show(a) => Self::Show(ShowOptions {
                session: a.session,
                // The declaration refuses the two together, so at most one is set.
                from: match (a.from, a.from_line) {
                    (Some(text), _) => Some(ShowFrom::Text(text)),
                    (None, Some(line)) => Some(ShowFrom::Line(line)),
                    (None, None) => None,
                },
                // At most one is set, as for the start.
                to: match (a.to, a.to_line) {
                    (Some(text), _) => Some(ShowTo::Text(text)),
                    (None, Some(line)) => Some(ShowTo::Line(line)),
                    (None, None) => None,
                },
                subagents: a.subagents,
                tools: a.tools,
                conversation: a.conversation,
                full: a.full,
                all_projects: a.all_projects,
                json: a.json,
                redact: a.redact,
            }),
            TranscriptVerb::Search(a) => Self::Search(SearchOptions {
                pattern: a.pattern,
                roles: a.roles,
                tool: a.tool,
                tools: a.tools,
                session: a.session,
                branch: a.branch,
                branch_worktrees: Vec::new(),
                since: a.since,
                all_projects: a.all_projects,
                subagents: a.subagents,
                json: a.json,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knowledge_architect_transcript::TranscriptVerb as Typed;

    /// The claim: each field of `transcript show` reaches the typed function.
    #[test]
    fn show_converts_every_field() {
        let args = TranscriptShowArgs {
            session: "s".to_string(),
            from: Some("f".to_string()),
            from_line: None,
            to: Some("t".to_string()),
            to_line: None,
            subagents: true,
            tools: true,
            conversation: true,
            full: true,
            all_projects: true,
            json: true,
            redact: true,
        };
        let Typed::Show(o) = TranscriptVerb::Show(args).into() else {
            panic!("another verb")
        };
        assert_eq!(o.session, "s");
        assert_eq!(o.from, Some(ShowFrom::Text("f".to_string())));
        assert_eq!(o.to, Some(ShowTo::Text("t".to_string())));
        assert!(
            o.subagents
                && o.tools
                && o.conversation
                && o.full
                && o.all_projects
                && o.json
                && o.redact
        );
    }

    /// The claim: `--from-line` and `--to-line` reach the typed function as a start and an end by
    /// line number.
    #[test]
    fn show_converts_a_start_by_line_number() {
        let args = TranscriptShowArgs {
            session: "s".to_string(),
            from: None,
            from_line: Some(12),
            to: None,
            to_line: Some(20),
            subagents: false,
            tools: false,
            conversation: false,
            full: false,
            all_projects: false,
            json: false,
            redact: false,
        };
        let Typed::Show(o) = TranscriptVerb::Show(args).into() else {
            panic!("another verb")
        };
        assert_eq!(o.from, Some(ShowFrom::Line(12)));
        assert_eq!(o.to, Some(ShowTo::Line(20)));
    }

    /// The claim: each field of `transcript search` reaches the typed function.
    #[test]
    fn search_converts_every_field() {
        let args = TranscriptSearchArgs {
            pattern: "p".to_string(),
            roles: vec!["owner".to_string()],
            tool: Some("t".to_string()),
            tools: true,
            session: Some("s".to_string()),
            branch: Some("b".to_string()),
            since: Some("d".to_string()),
            all_projects: true,
            subagents: true,
            json: true,
        };
        let Typed::Search(o) = TranscriptVerb::Search(args).into() else {
            panic!("another verb")
        };
        assert_eq!(o.pattern, "p");
        assert_eq!(o.roles, ["owner"]);
        assert_eq!(o.session.as_deref(), Some("s"));
        assert_eq!(
            (o.tool.as_deref(), o.branch.as_deref(), o.since.as_deref()),
            (Some("t"), Some("b"), Some("d"))
        );
        assert!(o.tools && o.all_projects && o.subagents && o.json);
    }
}
