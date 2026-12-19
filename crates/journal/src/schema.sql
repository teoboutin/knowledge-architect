-- Originals own their order and content. Queries can rebuild listing from
-- these alone. A later import cannot enter an earlier review boundary.
CREATE TABLE entries(
    seq INTEGER PRIMARY KEY,
    project TEXT NOT NULL,
    identity TEXT NOT NULL,
    recorded INTEGER NOT NULL DEFAULT (unixepoch()),
    context TEXT NOT NULL,
    event TEXT NOT NULL,
    UNIQUE(project,identity)
) STRICT;

CREATE VIEW projection AS
    SELECT seq, project,
           context ->> '$.family' AS family,
           context ->> '$.worker' AS worker,
           context ->> '$.operation' AS operation,
           context ->> '$.call' AS call,
           context ->> '$.invocation' AS invocation,
           event ->> '$.kind' AS kind
    FROM entries;

CREATE TABLE listing(
    seq INTEGER PRIMARY KEY REFERENCES entries(seq),
    project TEXT NOT NULL,
    family TEXT,
    worker TEXT,
    operation TEXT,
    call TEXT,
    invocation TEXT,
    kind TEXT NOT NULL
) STRICT;
CREATE INDEX family ON listing(project,family,seq);
CREATE INDEX worker ON listing(project,worker,seq);
CREATE INDEX operation ON listing(project,operation,seq);
CREATE INDEX invocation ON listing(project,invocation,seq);
