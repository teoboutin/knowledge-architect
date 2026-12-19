use super::*;
use std::io::{Read, Seek, SeekFrom};

#[derive(Default)]
pub(super) struct Stream {
    bytes: Vec<u8>,
    start: usize,
    scanned: usize,
    events: usize,
}

impl Stream {
    fn emit(&mut self, run: &Run, db: &mut Store, events: Vec<Event>) -> Result<(), String> {
        for event in events {
            self.events += 1;
            let name = format!("wire-{}", self.events);
            let fact = match event {
                Event::Session(id) => {
                    let event = Observation {
                        identity: name.clone(),
                        fact: Fact::Confirmed(id, None),
                    };
                    if !db.try_observe(&run.id, &run.unit, &event)? {
                        run.save(db, &format!("{name}-conflict"), Fact::Gap("conflicting native session, inspect the capture before relying on this reply".into()))?;
                    }
                    continue;
                }
                Event::Reply(text) => Fact::Answer(db.put(text.as_bytes())?),
                Event::Failure(reason) => Fact::Gap(reason),
                _ => continue,
            };
            run.save(db, &name, fact)?;
        }
        Ok(())
    }

    pub(super) fn poll(
        &mut self,
        run: &Run,
        db: &mut Store,
        decoder: &mut dyn Decoder,
    ) -> Result<(), String> {
        if self.bytes.len() > LIMIT {
            return Ok(());
        }
        let mut file = match fs::File::open(run.dir.join("stdout")) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            other => other.map_err(message)?,
        };
        file.seek(SeekFrom::Start(self.bytes.len() as u64))
            .map_err(message)?;
        file.take((LIMIT + 1 - self.bytes.len()) as u64)
            .read_to_end(&mut self.bytes)
            .map_err(message)?;
        let end = self.bytes.len().min(LIMIT);
        while let Some(index) = self.bytes[self.scanned..end]
            .iter()
            .position(|&b| b == b'\n')
        {
            let line = &self.bytes[self.start..self.scanned + index];
            if !line.trim_ascii().is_empty() {
                self.emit(run, db, decoder.record(line))?;
            }
            self.start = self.scanned + index + 1;
            self.scanned = self.start;
        }
        self.scanned = end;
        Ok(())
    }

    pub(super) fn drain(
        mut self,
        run: &Run,
        db: &mut Store,
        decoder: &mut dyn Decoder,
    ) -> Result<(), String> {
        self.poll(run, db, decoder)?;
        if self.bytes.len() <= LIMIT && run.dir.join("stdout.done").exists() {
            let line = &self.bytes[self.start..];
            if !line.trim_ascii().is_empty() {
                self.emit(run, db, decoder.record(line))?;
            }
        }
        self.emit(run, db, decoder.finish())?;
        let preparing = run.dir.join("preparing").exists();
        let failed = preparing && !run.dir.join("prepared").exists();
        if failed {
            run.save(
                db,
                "prerequisite",
                Fact::Gap(
                    "checkout preparation did not finish successfully. Worker skipped".into(),
                ),
            )?;
        }
        let mut sources = vec!["launcher"];
        if preparing {
            sources.push("preparation");
        }
        if !failed {
            sources.extend(["stdout", "stderr"]);
        }
        for source in sources {
            let bytes = match fs::File::open(run.dir.join(source)).and_then(|f| {
                let mut bytes = Vec::new();
                f.take((LIMIT + 1) as u64).read_to_end(&mut bytes)?;
                Ok(bytes)
            }) {
                Ok(bytes) => bytes,
                Err(e) => {
                    run.save(
                        db,
                        &format!("{source}-gap"),
                        Fact::Gap(format!("{source}: {e}")),
                    )?;
                    continue;
                }
            };
            if bytes.len() > LIMIT
                || source != "launcher" && !run.dir.join(format!("{source}.done")).exists()
            {
                run.save(
                    db,
                    &format!("{source}-gap"),
                    Fact::Gap(format!("incomplete {source} (capture limit {LIMIT} bytes)")),
                )?;
            }
            let artifact = db.put(&bytes[..bytes.len().min(LIMIT)])?;
            run.save(db, source, Fact::Capture(source.into(), artifact))?;
        }
        Ok(())
    }
}
