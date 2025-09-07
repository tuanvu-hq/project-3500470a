CREATE TYPE todo_status_enum AS ENUM ('open', 'closed');

CREATE TABLE todo (
  id bigserial,
  title text NOT NULL,
  status todo_status_enum NOT NULL DEFAULT 'open',
  cid bigint NOT NULL, -- creator user id
  mid bigint, -- modifier user id
  ctime timestamp
  with
    time zone DEFAULT now (),
    mtime timestamp
  with
    time zone
);

ALTER SEQUENCE todo_id_seq
RESTART WITH 1000;
