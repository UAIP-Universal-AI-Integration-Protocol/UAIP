-- Multi-tenant foundation
-- Introduces tenant entities, membership mapping, and tenant_id scoping on critical tables.

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE IF NOT EXISTS tenants (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    slug VARCHAR(120) NOT NULL UNIQUE,
    name VARCHAR(255) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'suspended', 'archived')),
    settings JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Deterministic default tenant for backward compatibility.
INSERT INTO tenants (id, slug, name, status, settings)
VALUES (
    '00000000-0000-0000-0000-000000000001'::UUID,
    'default',
    'Default Tenant',
    'active',
    '{"bootstrap": true}'::JSONB
)
ON CONFLICT (slug) DO NOTHING;

CREATE TABLE IF NOT EXISTS tenant_memberships (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role VARCHAR(100) NOT NULL DEFAULT 'viewer',
    is_owner BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, user_id)
);

CREATE INDEX IF NOT EXISTS idx_tenant_memberships_tenant ON tenant_memberships(tenant_id);
CREATE INDEX IF NOT EXISTS idx_tenant_memberships_user ON tenant_memberships(user_id);

ALTER TABLE users ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE devices ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE ai_agents ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE entity_roles ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE message_log ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE audit_log ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE orchestration_rules ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE workflows ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE scenarios ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE scenario_executions ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE workflow_executions ADD COLUMN IF NOT EXISTS tenant_id UUID;

UPDATE users
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE devices
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE ai_agents
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE entity_roles
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE message_log
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE audit_log
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE orchestration_rules
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE workflows
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE scenarios
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE scenario_executions
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

UPDATE workflow_executions
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

ALTER TABLE users ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE devices ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE ai_agents ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE entity_roles ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE message_log ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE audit_log ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE orchestration_rules ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE workflows ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE scenarios ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE scenario_executions ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;
ALTER TABLE workflow_executions ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;

ALTER TABLE users ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE devices ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE ai_agents ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE entity_roles ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE message_log ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE audit_log ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE orchestration_rules ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE workflows ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE scenarios ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE scenario_executions ALTER COLUMN tenant_id SET NOT NULL;
ALTER TABLE workflow_executions ALTER COLUMN tenant_id SET NOT NULL;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'users_tenant_id_fkey'
    ) THEN
        ALTER TABLE users
        ADD CONSTRAINT users_tenant_id_fkey
        FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE RESTRICT;
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'devices_tenant_id_fkey'
    ) THEN
        ALTER TABLE devices
        ADD CONSTRAINT devices_tenant_id_fkey
        FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE RESTRICT;
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ai_agents_tenant_id_fkey'
    ) THEN
        ALTER TABLE ai_agents
        ADD CONSTRAINT ai_agents_tenant_id_fkey
        FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE RESTRICT;
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'entity_roles_tenant_id_fkey'
    ) THEN
        ALTER TABLE entity_roles
        ADD CONSTRAINT entity_roles_tenant_id_fkey
        FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE;
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'message_log_tenant_id_fkey'
    ) THEN
        ALTER TABLE message_log
        ADD CONSTRAINT message_log_tenant_id_fkey
        FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE;
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'audit_log_tenant_id_fkey'
    ) THEN
        ALTER TABLE audit_log
        ADD CONSTRAINT audit_log_tenant_id_fkey
        FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE;
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS idx_users_tenant_id ON users(tenant_id);
CREATE INDEX IF NOT EXISTS idx_devices_tenant_id ON devices(tenant_id);
CREATE INDEX IF NOT EXISTS idx_ai_agents_tenant_id ON ai_agents(tenant_id);
CREATE INDEX IF NOT EXISTS idx_entity_roles_tenant_id ON entity_roles(tenant_id);
CREATE INDEX IF NOT EXISTS idx_message_log_tenant_created ON message_log(tenant_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_log_tenant_timestamp ON audit_log(tenant_id, timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_orchestration_rules_tenant ON orchestration_rules(tenant_id);
CREATE INDEX IF NOT EXISTS idx_workflows_tenant ON workflows(tenant_id);
CREATE INDEX IF NOT EXISTS idx_scenarios_tenant ON scenarios(tenant_id);
CREATE INDEX IF NOT EXISTS idx_scenario_executions_tenant ON scenario_executions(tenant_id);
CREATE INDEX IF NOT EXISTS idx_workflow_executions_tenant ON workflow_executions(tenant_id);

-- Backfill primary membership from users table.
INSERT INTO tenant_memberships (tenant_id, user_id, role, is_owner)
SELECT
    u.tenant_id,
    u.id,
    u.role,
    CASE WHEN u.role = 'admin' THEN TRUE ELSE FALSE END
FROM users u
ON CONFLICT (tenant_id, user_id) DO NOTHING;

-- Keep role assignments tenant-scoped uniqueness.
DO $$
BEGIN
    IF EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'entity_roles_entity_id_entity_type_role_id_key'
    ) THEN
        ALTER TABLE entity_roles DROP CONSTRAINT entity_roles_entity_id_entity_type_role_id_key;
    END IF;
END $$;

CREATE UNIQUE INDEX IF NOT EXISTS idx_entity_roles_tenant_entity_role_unique
ON entity_roles(tenant_id, entity_id, entity_type, role_id);

DO $$
BEGIN
    IF to_regclass('public.update_updated_at_column') IS NOT NULL THEN
        DROP TRIGGER IF EXISTS trg_tenants_updated_at ON tenants;
        CREATE TRIGGER trg_tenants_updated_at
            BEFORE UPDATE ON tenants
            FOR EACH ROW
            EXECUTE FUNCTION update_updated_at_column();
    END IF;
END $$;

COMMENT ON TABLE tenants IS 'Tenant workspace (organization/account) for multi-tenant isolation';
COMMENT ON TABLE tenant_memberships IS 'User membership and role binding inside a tenant';
