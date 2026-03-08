-- Device discovery runtime foundation
-- Adds tenant-scoped discovery profiles, runs and persisted candidates.

CREATE TABLE IF NOT EXISTS discovery_profiles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    protocol VARCHAR(20) NOT NULL CHECK (protocol IN ('mqtt', 'modbus', 'opcua', 'mdns', 'upnp')),
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    config JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_run_at TIMESTAMPTZ,
    UNIQUE (tenant_id, name)
);

CREATE TABLE IF NOT EXISTS discovery_runs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    profile_id UUID NOT NULL REFERENCES discovery_profiles(id) ON DELETE CASCADE,
    protocol VARCHAR(20) NOT NULL CHECK (protocol IN ('mqtt', 'modbus', 'opcua', 'mdns', 'upnp')),
    state VARCHAR(20) NOT NULL DEFAULT 'queued' CHECK (state IN ('queued', 'running', 'completed', 'failed', 'cancelled')),
    requested_by TEXT NOT NULL,
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    summary JSONB NOT NULL DEFAULT '{}'::JSONB,
    error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS discovery_candidates (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    profile_id UUID NOT NULL REFERENCES discovery_profiles(id) ON DELETE CASCADE,
    run_id UUID NOT NULL REFERENCES discovery_runs(id) ON DELETE CASCADE,
    protocol VARCHAR(20) NOT NULL CHECK (protocol IN ('mqtt', 'modbus', 'opcua', 'mdns', 'upnp')),
    dedupe_key TEXT NOT NULL,
    display_name VARCHAR(255) NOT NULL,
    endpoint JSONB NOT NULL DEFAULT '{}'::JSONB,
    identity JSONB NOT NULL DEFAULT '{}'::JSONB,
    capabilities JSONB NOT NULL DEFAULT '[]'::JSONB,
    metadata JSONB NOT NULL DEFAULT '{}'::JSONB,
    raw_payload JSONB NOT NULL DEFAULT '{}'::JSONB,
    confidence DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    approval_state VARCHAR(20) NOT NULL DEFAULT 'new' CHECK (approval_state IN ('new', 'approved', 'ignored', 'registered', 'duplicate', 'error')),
    device_id TEXT,
    first_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_discovery_profiles_tenant_protocol
ON discovery_profiles(tenant_id, protocol, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_discovery_runs_tenant_created
ON discovery_runs(tenant_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_discovery_runs_profile_created
ON discovery_runs(profile_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_discovery_candidates_tenant_seen
ON discovery_candidates(tenant_id, last_seen_at DESC);

CREATE INDEX IF NOT EXISTS idx_discovery_candidates_run
ON discovery_candidates(run_id, last_seen_at DESC);

CREATE INDEX IF NOT EXISTS idx_discovery_candidates_profile
ON discovery_candidates(profile_id, last_seen_at DESC);

CREATE INDEX IF NOT EXISTS idx_discovery_candidates_state
ON discovery_candidates(tenant_id, approval_state, last_seen_at DESC);

CREATE UNIQUE INDEX IF NOT EXISTS idx_discovery_candidates_tenant_protocol_dedupe
ON discovery_candidates(tenant_id, protocol, dedupe_key);

COMMENT ON TABLE discovery_profiles IS 'Tenant-scoped discovery profiles for network and broker scans';
COMMENT ON TABLE discovery_runs IS 'On-demand discovery scan executions';
COMMENT ON TABLE discovery_candidates IS 'Persisted discovery results awaiting approval into the device registry';
