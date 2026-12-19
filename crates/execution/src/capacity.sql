CREATE TABLE capacity(
    singleton INTEGER PRIMARY KEY CHECK(singleton=1),
    workers INTEGER NOT NULL CHECK(workers>0)
) STRICT;
INSERT INTO capacity VALUES(1,20);
ALTER TABLE operations ADD COLUMN workers INTEGER CHECK(workers>0);
ALTER TABLE operations ADD COLUMN cancelled INTEGER NOT NULL DEFAULT 0 CHECK(cancelled IN (0,1));

CREATE INDEX occupied ON attempts(conversation)
    WHERE runner IS NOT NULL AND (stopped IS NULL OR (lease IS NOT NULL AND released=0));
CREATE VIEW occupied_workers AS
    SELECT c.operation FROM attempts a JOIN conversations c ON a.conversation=c.id
    WHERE a.runner IS NOT NULL AND (a.stopped IS NULL OR (a.lease IS NOT NULL AND a.released=0));
