-- Adapter instance catalog
-- Adds tenant-scoped managed adapter instances and tracked operation runs.

CREATE TABLE IF NOT EXISTS adapter_instances (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    kind VARCHAR(50) NOT NULL CHECK (
        kind IN ('http', 'websocket', 'mqtt', 'modbus', 'opcua', 'webrtc', 'kafka', 'amqp')
    ),
    status VARCHAR(20) NOT NULL DEFAULT 'draft' CHECK (
        status IN ('draft', 'active', 'inactive', 'error')
    ),
    config_public JSONB NOT NULL DEFAULT '{}'::JSONB,
    config_secret_encrypted TEXT,
    capabilities JSONB NOT NULL DEFAULT '[]'::JSONB,
    last_tested_at TIMESTAMPTZ,
    last_test_status VARCHAR(20) CHECK (last_test_status IN ('success', 'failed')),
    last_test_message TEXT,
    last_health_at TIMESTAMPTZ,
    health_snapshot JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, name)
);

CREATE INDEX IF NOT EXISTS idx_adapter_instances_tenant ON adapter_instances(tenant_id);
CREATE INDEX IF NOT EXISTS idx_adapter_instances_kind ON adapter_instances(tenant_id, kind);
CREATE INDEX IF NOT EXISTS idx_adapter_instances_status ON adapter_instances(tenant_id, status);

CREATE TABLE IF NOT EXISTS adapter_operation_runs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    adapter_instance_id UUID NOT NULL REFERENCES adapter_instances(id) ON DELETE CASCADE,
    operation_kind VARCHAR(100) NOT NULL,
    request_payload JSONB NOT NULL DEFAULT '{}'::JSONB,
    response_payload JSONB,
    status VARCHAR(20) NOT NULL CHECK (status IN ('running', 'succeeded', 'failed')),
    error_message TEXT,
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    finished_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_adapter_operation_runs_tenant
    ON adapter_operation_runs(tenant_id, started_at DESC);
CREATE INDEX IF NOT EXISTS idx_adapter_operation_runs_adapter
    ON adapter_operation_runs(adapter_instance_id, started_at DESC);
CREATE INDEX IF NOT EXISTS idx_adapter_operation_runs_status
    ON adapter_operation_runs(tenant_id, status);

DO $$
BEGIN
    IF to_regclass('public.update_updated_at_column') IS NOT NULL THEN
        DROP TRIGGER IF EXISTS trg_adapter_instances_updated_at ON adapter_instances;
        CREATE TRIGGER trg_adapter_instances_updated_at
            BEFORE UPDATE ON adapter_instances
            FOR EACH ROW
            EXECUTE FUNCTION update_updated_at_column();
    END IF;
END $$;

COMMENT ON TABLE adapter_instances IS 'Managed adapter instances with tenant-scoped configuration and secrets';
COMMENT ON TABLE adapter_operation_runs IS 'Execution log for managed adapter operations';
