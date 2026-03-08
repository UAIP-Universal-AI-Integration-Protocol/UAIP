-- AI runtime foundation
-- Adds tenant-aware provider configuration and persisted AI session message history.

CREATE TABLE IF NOT EXISTS ai_provider_configs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    provider_kind VARCHAR(50) NOT NULL CHECK (
        provider_kind IN ('mock', 'openai_compatible', 'anthropic', 'ollama')
    ),
    base_url TEXT,
    model VARCHAR(255) NOT NULL,
    api_key_env VARCHAR(255),
    system_prompt TEXT,
    headers JSONB NOT NULL DEFAULT '{}'::JSONB,
    config JSONB NOT NULL DEFAULT '{}'::JSONB,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, name)
);

CREATE INDEX IF NOT EXISTS idx_ai_provider_configs_tenant ON ai_provider_configs(tenant_id);
CREATE INDEX IF NOT EXISTS idx_ai_provider_configs_enabled ON ai_provider_configs(tenant_id, enabled);

ALTER TABLE ai_sessions ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE ai_sessions ADD COLUMN IF NOT EXISTS provider_config_id UUID;
ALTER TABLE ai_sessions ADD COLUMN IF NOT EXISTS title VARCHAR(255);
ALTER TABLE ai_sessions ADD COLUMN IF NOT EXISTS metadata JSONB NOT NULL DEFAULT '{}'::JSONB;

UPDATE ai_sessions AS session
SET tenant_id = agent.tenant_id
FROM ai_agents AS agent
WHERE session.agent_id = agent.id
  AND session.tenant_id IS NULL;

ALTER TABLE ai_sessions
    ALTER COLUMN tenant_id SET DEFAULT '00000000-0000-0000-0000-000000000001'::UUID;

UPDATE ai_sessions
SET tenant_id = '00000000-0000-0000-0000-000000000001'::UUID
WHERE tenant_id IS NULL;

ALTER TABLE ai_sessions
    ALTER COLUMN tenant_id SET NOT NULL;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ai_sessions_tenant_id_fkey'
    ) THEN
        ALTER TABLE ai_sessions
            ADD CONSTRAINT ai_sessions_tenant_id_fkey
            FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE;
    END IF;
END $$;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ai_sessions_provider_config_id_fkey'
    ) THEN
        ALTER TABLE ai_sessions
            ADD CONSTRAINT ai_sessions_provider_config_id_fkey
            FOREIGN KEY (provider_config_id) REFERENCES ai_provider_configs(id) ON DELETE SET NULL;
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS idx_ai_sessions_tenant ON ai_sessions(tenant_id, started_at DESC);
CREATE INDEX IF NOT EXISTS idx_ai_sessions_provider ON ai_sessions(provider_config_id);

CREATE TABLE IF NOT EXISTS ai_session_messages (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    session_id UUID NOT NULL REFERENCES ai_sessions(id) ON DELETE CASCADE,
    role VARCHAR(20) NOT NULL CHECK (role IN ('system', 'user', 'assistant', 'tool')),
    content TEXT NOT NULL,
    tool_name VARCHAR(255),
    tool_calls JSONB,
    tool_results JSONB,
    provider_response JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ai_session_messages_session ON ai_session_messages(session_id, created_at ASC);
CREATE INDEX IF NOT EXISTS idx_ai_session_messages_tenant ON ai_session_messages(tenant_id, created_at DESC);

DO $$
BEGIN
    IF to_regclass('public.update_updated_at_column') IS NOT NULL THEN
        DROP TRIGGER IF EXISTS trg_ai_provider_configs_updated_at ON ai_provider_configs;
        CREATE TRIGGER trg_ai_provider_configs_updated_at
            BEFORE UPDATE ON ai_provider_configs
            FOR EACH ROW
            EXECUTE FUNCTION update_updated_at_column();
    END IF;
END $$;

COMMENT ON TABLE ai_provider_configs IS 'Tenant-scoped AI provider endpoints and model defaults';
COMMENT ON TABLE ai_session_messages IS 'Persistent AI conversation history, tool calls and tool results';
