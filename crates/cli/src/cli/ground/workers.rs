//! Resolve both roles before creating Work. A missing client blocks only
//! the next launch for that role, so replay can remain offline.
use super::{GroundArgs, Manifest};
use knowledge_architect_agents::{Backend, Event, Target, WorkerRequest};
use knowledge_architect_model::{ManifestFinding, ModelFinding};
use std::sync::atomic::AtomicBool;

pub(super) struct Workers<'a> {
    manifest: &'a Manifest,
    seed: Box<dyn Backend>,
    search: Box<dyn Backend>,
}

impl<'a> Workers<'a> {
    pub(super) fn resolve(args: &mut GroundArgs, manifest: &'a Manifest) -> Result<Self, String> {
        let worker = args.worker.get_or_insert_with(|| {
            if manifest.serves_claude() {
                "claude".into()
            } else {
                "codex".into()
            }
        });
        args.seed_worker.get_or_insert_with(|| worker.clone());
        let clients = Self::saved(args, manifest)?;
        clients.enabled("seed-review", manifest)?;
        clients.enabled("search", manifest)?;
        Ok(clients)
    }

    fn enabled(&self, role: &str, manifest: &Manifest) -> Result<(), String> {
        if manifest.complaints().iter().any(|f| {
            matches!(f, ModelFinding::Manifest(found)
            if matches!(found.kind, ManifestFinding::UnknownHarness { .. }))
        }) {
            return Err(
                "resolve the unknown harness in knowledge-architect.toml before dispatch".into(),
            );
        }
        let harness = self.target(role).harness;
        match harness.as_str() {
            "claude" if manifest.serves_claude() => Ok(()),
            "codex" if manifest.serves_codex() => Ok(()),
            _ => Err(format!(
                "{harness} workers are not enabled in knowledge-architect.toml"
            )),
        }
    }

    pub(super) fn saved(args: &GroundArgs, manifest: &'a Manifest) -> Result<Self, String> {
        let (Some(worker), Some(reviewer)) = (&args.worker, &args.seed_worker) else {
            return Err("this search predates pinned worker choices. Inspect the existing evidence before starting a new search".into());
        };
        Self::clients(manifest, worker, &args.model, reviewer, &args.seed_model)
    }

    pub(super) fn single(
        manifest: &'a Manifest,
        provider: &str,
        model: &Option<String>,
        starting: bool,
    ) -> Result<Self, String> {
        let clients = Self::clients(manifest, provider, model, provider, model)?;
        if starting {
            clients.enabled("verification", manifest)?;
        }
        Ok(clients)
    }

    fn clients(
        manifest: &'a Manifest,
        worker: &str,
        model: &Option<String>,
        reviewer: &str,
        seed_model: &Option<String>,
    ) -> Result<Self, String> {
        let client = |harness: &str, model: &Option<String>| -> Result<Box<dyn Backend>, String> {
            if model
                .as_ref()
                .is_some_and(|s| s.trim().is_empty() || s.contains(['\n', '\r', '\0']))
            {
                return Err("supply a nonempty model name on one line".into());
            }
            match harness {
                "claude" => Ok(Box::new(knowledge_architect_claude::Claude {
                    executable: "claude".into(),
                    model: model.clone(),
                })),
                "codex" => Ok(Box::new(knowledge_architect_codex::Codex {
                    executable: "codex".into(),
                    model: model.clone(),
                })),
                _ => Err(format!(
                    "{harness} workers are not enabled in knowledge-architect.toml"
                )),
            }
        };
        Ok(Self {
            manifest,
            seed: client(reviewer, seed_model)?,
            search: client(worker, model)?,
        })
    }
}

fn select<T>(role: &str, seed: T, search: T) -> T {
    if role == "seed-review" {
        seed
    } else {
        search
    }
}

impl Backend for Workers<'_> {
    fn target(&self, role: &str) -> Target {
        select(role, &self.seed, &self.search).target(role)
    }

    fn preflight(&self, role: &str) -> Result<(), String> {
        self.enabled(role, self.manifest)?;
        select(role, &self.seed, &self.search).preflight(role)?;
        let current = Manifest::load(self.manifest.root())?;
        if current.pin() != self.manifest.pin() {
            return Err(
                "project pin changed during dispatch, restart with the pinned client".into(),
            );
        }
        self.enabled(role, &current)
    }

    fn run(
        &mut self,
        request: &WorkerRequest,
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(Event) -> Result<(), String>,
    ) -> Result<(), String> {
        select(&request.role, &mut self.seed, &mut self.search).run(request, cancel, emit)
    }
}
