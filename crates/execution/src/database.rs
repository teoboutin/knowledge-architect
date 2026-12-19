use super::*;

const APPLICATION: i64 = 0x4b4c4558;
const VERSION: i64 = 2;

/// A connection restricted to one project's operations in this clone.
pub struct Store {
    pub(super) db: Connection,
    pub(super) project: String,
    pub(super) location: Location,
    #[cfg(target_os = "linux")]
    pub(super) checkout: std::path::PathBuf,
}

fn format(db: &Connection, initialize: bool) -> Result<(), String> {
    let app: i64 = db
        .pragma_query_value(None, "application_id", |r| r.get(0))
        .map_err(message)?;
    let version: i64 = db
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(message)?;
    if (app, version) == (APPLICATION, VERSION) {
        return Ok(());
    }
    if !initialize && (app, version) == (APPLICATION, 1) {
        return Err("open the execution store for writing once to upgrade schema 1".into());
    }
    if initialize
        && (app, version) == (0, 0)
        && !db
            .prepare("SELECT 1 FROM sqlite_schema")
            .map_err(message)?
            .exists([])
            .map_err(message)?
    {
        db.execute_batch(include_str!("schema.sql"))
            .map_err(message)?;
        db.pragma_update(None, "application_id", APPLICATION)
            .map_err(message)?;
    } else if !initialize || (app, version) != (APPLICATION, 1) {
        return Err(format!("incompatible execution database (application {app}, schema {version}). Keep the state directory and reopen with a compatible binary."));
    }
    db.execute_batch(include_str!("capacity.sql"))
        .map_err(message)?;
    db.pragma_update(None, "user_version", VERSION)
        .map_err(message)?;
    Ok(())
}

impl Store {
    /// Initialize an empty store and register the checkout-relative project.
    ///
    /// # Errors
    /// The location is unsafe, the format is unknown or SQLite refuses the transaction.
    pub fn open(project: &Path) -> Result<Self, String> {
        #[cfg(target_os = "linux")]
        let checkout = project.canonicalize().map_err(message)?;
        let location = Location::open(project)?;
        location.database_present()?;
        let mut db = Connection::open(location.database()).map_err(message)?;
        db.pragma_update(None, "foreign_keys", true)
            .map_err(message)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(message)?;
        format(&tx, true)?;
        tx.execute(
            "INSERT INTO projects(prefix) VALUES (?) ON CONFLICT(prefix) DO NOTHING",
            [location.prefix()],
        )
        .map_err(message)?;
        let project = tx
            .query_row(
                "SELECT id FROM projects WHERE prefix=?",
                [location.prefix()],
                |r| r.get(0),
            )
            .map_err(message)?;
        tx.commit().map_err(message)?;
        Ok(Self {
            db,
            project,
            location,
            #[cfg(target_os = "linux")]
            checkout,
        })
    }

    /// Inspect without initializing, migrating or registering a project.
    ///
    /// # Errors
    /// The location, database or stored format cannot be verified.
    pub fn existing(project: &Path) -> Result<Option<Self>, String> {
        let Some(location) = Location::existing(project)? else {
            return Ok(None);
        };
        if !location.database_present()? {
            return Ok(None);
        }
        let db = Connection::open_with_flags(
            location.database(),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(message)?;
        format(&db, false)?;
        #[cfg(target_os = "linux")]
        let checkout = project.canonicalize().map_err(message)?;
        let project = db
            .query_row(
                "SELECT id FROM projects WHERE prefix=?",
                [location.prefix()],
                |r| r.get(0),
            )
            .optional()
            .map_err(message)?;
        Ok(project.map(|project| Self {
            db,
            project,
            location,
            #[cfg(target_os = "linux")]
            checkout,
        }))
    }

    /// Publish immutable data before referring to it from a transaction.
    ///
    /// # Errors
    /// The store is read-only or publishing the bytes fails.
    pub fn put(&self, bytes: &[u8]) -> Result<Artifact, String> {
        if self.db.is_readonly("main").map_err(message)? {
            return Err("read-only execution store".into());
        }
        self.location.put(bytes)
    }

    /// Local inspection path. Use read for verified input to another operation.
    pub fn inspection_path(&self, id: &Artifact) -> std::path::PathBuf {
        self.location
            .directory()
            .join("artifacts")
            .join(id.digest())
    }

    /// Load and verify immutable data.
    ///
    /// # Errors
    /// The bytes are unavailable or invalid.
    pub fn read(&self, id: &Artifact) -> Result<Vec<u8>, String> {
        self.location.read(id)
    }
}
