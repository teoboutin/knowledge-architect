//! Check the selected backend before launch, including after authentication.
use super::Manifest;
use knowledge_architect_agents::{Backend, Prepared, Target, WorkerRequest};
use knowledge_architect_model::{ManifestFinding, ModelFinding};

pub(in crate::cli) struct Workers<'a> {
    manifest: &'a Manifest,
    client: Box<dyn Backend>,
}

impl<'a> Workers<'a> {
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

    pub(in crate::cli) fn single(
        manifest: &'a Manifest,
        provider: &str,
        model: &Option<String>,
        starting: bool,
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
        let worker = Self {
            manifest,
            client: client(provider, model)?,
        };
        if starting {
            worker.enabled("verification", manifest)?;
        }
        Ok(worker)
    }
}

impl Backend for Workers<'_> {
    fn target(&self, role: &str) -> Target {
        self.client.target(role)
    }

    fn preflight(&self, role: &str) -> Result<(), String> {
        self.enabled(role, self.manifest)?;
        self.client.preflight(role)?;
        let current = Manifest::load(self.manifest.root())?;
        if current.pin() != self.manifest.pin() {
            return Err(
                "project pin changed during dispatch, restart with the pinned client".into(),
            );
        }
        self.enabled(role, &current)
    }

    fn prepare(&self, request: &WorkerRequest) -> Result<Prepared, String> {
        self.client.prepare(request)
    }
}
