-- Automation Runtime Persistence
-- Persists scenario definitions/executions and workflow execution runtime state.

CREATE TABLE IF NOT EXISTS scenarios (
    id TEXT PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    triggers JSONB NOT NULL DEFAULT '[]'::JSONB,
    actions JSONB NOT NULL DEFAULT '[]'::JSONB,
    state VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (state IN ('active', 'inactive', 'executing', 'completed', 'failed')),
    metadata JSONB NOT NULL DEFAULT '{}'::JSONB,
    execution_count BIGINT NOT NULL DEFAULT 0,
    last_triggered TIMESTAMPTZ,
    last_result TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_scenarios_enabled ON scenarios(enabled);
CREATE INDEX IF NOT EXISTS idx_scenarios_state ON scenarios(state);
CREATE INDEX IF NOT EXISTS idx_scenarios_updated_at ON scenarios(updated_at DESC);

CREATE TABLE IF NOT EXISTS scenario_executions (
    id TEXT PRIMARY KEY,
    scenario_id TEXT NOT NULL REFERENCES scenarios(id) ON DELETE CASCADE,
    trigger VARCHAR(50) NOT NULL CHECK (trigger IN ('device_event', 'schedule', 'manual', 'rule_triggered', 'webhook', 'system_event')),
    state VARCHAR(20) NOT NULL CHECK (state IN ('active', 'inactive', 'executing', 'completed', 'failed')),
    trigger_context JSONB NOT NULL DEFAULT '{}'::JSONB,
    actions_executed JSONB NOT NULL DEFAULT '[]'::JSONB,
    error TEXT,
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_scenario_executions_scenario_started
ON scenario_executions(scenario_id, started_at DESC);
CREATE INDEX IF NOT EXISTS idx_scenario_executions_state ON scenario_executions(state);
CREATE INDEX IF NOT EXISTS idx_scenario_executions_completed_at ON scenario_executions(completed_at);

CREATE TABLE IF NOT EXISTS workflow_executions (
    id TEXT PRIMARY KEY,
    workflow_id TEXT NOT NULL,
    state VARCHAR(20) NOT NULL CHECK (state IN ('pending', 'running', 'completed', 'failed', 'paused', 'cancelled')),
    execution_data JSONB NOT NULL,
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_workflow_executions_workflow_started
ON workflow_executions(workflow_id, started_at DESC);
CREATE INDEX IF NOT EXISTS idx_workflow_executions_state ON workflow_executions(state);
CREATE INDEX IF NOT EXISTS idx_workflow_executions_completed_at ON workflow_executions(completed_at);

DROP TRIGGER IF EXISTS trg_scenarios_updated_at ON scenarios;
CREATE TRIGGER trg_scenarios_updated_at
    BEFORE UPDATE ON scenarios
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

DROP TRIGGER IF EXISTS trg_scenario_executions_updated_at ON scenario_executions;
CREATE TRIGGER trg_scenario_executions_updated_at
    BEFORE UPDATE ON scenario_executions
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

DROP TRIGGER IF EXISTS trg_workflow_executions_updated_at ON workflow_executions;
CREATE TRIGGER trg_workflow_executions_updated_at
    BEFORE UPDATE ON workflow_executions
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

COMMENT ON TABLE scenarios IS 'Automation scenario definitions and runtime metadata';
COMMENT ON TABLE scenario_executions IS 'Scenario execution history with action results';
COMMENT ON TABLE workflow_executions IS 'Persisted workflow execution runtime state';
