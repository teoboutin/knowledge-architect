CREATE TABLE projects(
    prefix TEXT PRIMARY KEY,
    id TEXT NOT NULL UNIQUE DEFAULT (lower(hex(randomblob(16))))
) STRICT;

CREATE TABLE operations(
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    project TEXT NOT NULL REFERENCES projects(id),
    session TEXT NOT NULL,
    summary TEXT NOT NULL,
    created INTEGER NOT NULL DEFAULT (unixepoch()),
    driver TEXT NOT NULL,
    version INTEGER NOT NULL,
    revision INTEGER NOT NULL DEFAULT 0,
    checkpoint BLOB NOT NULL
) STRICT;
CREATE INDEX discovery ON operations(project, session, created DESC);

CREATE TABLE conversations(
    id TEXT PRIMARY KEY,
    operation TEXT NOT NULL REFERENCES operations(id),
    harness TEXT NOT NULL,
    requested TEXT,
    confirmed TEXT,
    location TEXT,
    UNIQUE(harness, confirmed)
) STRICT;

CREATE TABLE exchanges(
    conversation TEXT REFERENCES conversations(id),
    position INTEGER CHECK(position > 0),
    request BLOB NOT NULL,
    PRIMARY KEY(conversation, position)
) STRICT;

CREATE TABLE attempts(
    conversation TEXT,
    position INTEGER,
    number INTEGER CHECK(number > 0),
    runner TEXT,
    scope TEXT UNIQUE,
    claimed INTEGER,
    stopped TEXT,
    lease TEXT,
    released INTEGER NOT NULL DEFAULT 0 CHECK(released IN (0,1)),
    finished BLOB,
    incorporated INTEGER CHECK(incorporated IS NULL OR incorporated > 0),
    PRIMARY KEY(conversation, position, number),
    FOREIGN KEY(conversation, position) REFERENCES exchanges(conversation, position)
) STRICT;

CREATE TABLE observations(
    conversation TEXT,
    position INTEGER,
    number INTEGER,
    identity TEXT,
    fact BLOB NOT NULL,
    PRIMARY KEY(conversation, position, number, identity),
    FOREIGN KEY(conversation, position, number) REFERENCES attempts(conversation, position, number)
) STRICT;
