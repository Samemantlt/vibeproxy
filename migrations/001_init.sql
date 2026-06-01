-- Subscriptions
CREATE TABLE IF NOT EXISTS subscriptions (
    id              TEXT PRIMARY KEY NOT NULL,
    name            TEXT NOT NULL,
    url             TEXT NOT NULL,
    last_fetched_at INTEGER,
    created_at      INTEGER NOT NULL
);

-- Profiles (parsed VLESS URIs, one row per endpoint)
CREATE TABLE IF NOT EXISTS profiles (
    id              TEXT PRIMARY KEY NOT NULL,
    subscription_id TEXT REFERENCES subscriptions(id) ON DELETE CASCADE,
    name            TEXT,
    address         TEXT NOT NULL,
    port            INTEGER NOT NULL,
    uuid            TEXT NOT NULL,
    network         TEXT,          -- tcp | ws | grpc | h2 | httpupgrade
    path            TEXT,
    host            TEXT,
    tls             INTEGER NOT NULL DEFAULT 0,  -- 0=false, 1=true
    sni             TEXT,
    fingerprint     TEXT,
    flow            TEXT,
    raw_uri         TEXT NOT NULL,
    created_at      INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS profiles_subscription_id ON profiles(subscription_id);

-- Reusable named inbound endpoint definitions
CREATE TABLE IF NOT EXISTS inbounds (
    id         TEXT PRIMARY KEY NOT NULL,
    label      TEXT,
    protocol   TEXT NOT NULL DEFAULT 'socks', -- socks | http
    bind       TEXT NOT NULL DEFAULT '127.0.0.1',
    port       INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

-- Handlebars config templates
CREATE TABLE IF NOT EXISTS templates (
    id          TEXT PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL,
    description TEXT,
    body        TEXT NOT NULL,
    is_builtin  INTEGER NOT NULL DEFAULT 0,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);

-- Proxy sessions (one XRay process each)
CREATE TABLE IF NOT EXISTS sessions (
    id              TEXT PRIMARY KEY NOT NULL,
    name            TEXT,
    template_id     TEXT REFERENCES templates(id),
    status          TEXT NOT NULL DEFAULT 'stopped', -- running | stopped | crashed
    started_at      INTEGER NOT NULL,
    stopped_at      INTEGER,
    rendered_config TEXT
);

-- Ordered outbound chain for a session (position = 0 is first hop)
CREATE TABLE IF NOT EXISTS session_outbounds (
    session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    position   INTEGER NOT NULL,
    PRIMARY KEY (session_id, position)
);

-- Inbounds selected for a session
CREATE TABLE IF NOT EXISTS session_inbounds (
    session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    inbound_id TEXT NOT NULL REFERENCES inbounds(id),
    PRIMARY KEY (session_id, inbound_id)
);

-- Application key-value settings
CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

INSERT OR IGNORE INTO settings (key, value) VALUES
    ('xray_binary_path', ''),
    ('app_port',         '7878'),
    ('open_browser',     'true');
