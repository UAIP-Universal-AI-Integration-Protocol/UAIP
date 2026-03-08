export interface HealthResponse {
    status: string
    version: string
    timestamp: string
}

export type HealthStatus = "healthy" | "degraded" | "unhealthy"

export interface DependencyHealth {
    name: string
    status: HealthStatus
    response_time_ms?: number | null
    message?: string | null
}

export interface HealthCheckResponse {
    status: HealthStatus
    version: string
    uptime_seconds: number
    timestamp: string
    dependencies: DependencyHealth[]
}

export interface DeviceInfo {
    device_id: string
    name: string
    device_type: string
    status: "online" | "offline" | "maintenance" | "error" | "deactivated"
    last_seen: string | null
}

export interface DeviceListResponse {
    devices: DeviceInfo[]
    total: number
}

export interface DeviceRegistrationRequest {
    device_id: string
    device_type: string
    name: string
    manufacturer?: string
    model?: string
    capabilities: string[]
}

export interface CommandRequest {
    action: string
    parameters?: Record<string, unknown>
    priority?: "low" | "normal" | "high" | "critical"
}

export interface CommandResponse {
    message_id: string
    status: string
    queued_at: string
}

export interface DeviceStatusResponse {
    device_id: string
    status: string
    last_seen: string | null
}

export interface DeviceCapabilitiesResponse {
    device_id: string
    capabilities: unknown
}

export interface DeviceHealthResponse {
    device_id: string
    status: string
    health: string
    last_seen: string | null
    message: string
}

export interface TelemetryPoint {
    timestamp: string
    data: Record<string, unknown> | unknown
    source: string
}

export interface TelemetryResponse {
    device_id: string
    points: TelemetryPoint[]
}

export interface UserInfo {
    id: string
    name: string
    email: string
    role: string
    active: boolean
    last_login: string | null
    created_at: string
}

export interface UserListResponse {
    users: UserInfo[]
    total: number
}

export interface TenantInfo {
    id: string
    slug: string
    name: string
    status: "active" | "suspended" | "archived"
    settings: Record<string, unknown>
    created_at: string
}

export interface TenantListResponse {
    tenants: TenantInfo[]
    total: number
}

export type AgentType =
    | "conversational"
    | "automation"
    | "monitoring"
    | "control"
    | "diagnostic"
    | "predictive"
    | "multi_purpose"
    | "custom"

export interface AgentSummary {
    id: string
    client_id: string
    name: string
    agent_type: AgentType
    version: string
    provider: string
    scopes: string[]
    active: boolean
    registered_at: string
}

export interface AgentListResponse {
    agents: AgentSummary[]
    total: number
}

export interface RegisterAgentRequest {
    name: string
    agent_type: AgentType
    version?: string
    provider?: string
}

export interface AgentResponse {
    id: string
    client_id: string
    client_secret: string
    name: string
    agent_type: AgentType
    version: string
    provider: string
    scopes: string[]
    config: Record<string, unknown>
    registered_at: string
}

export interface CreateSessionRequest {
    agent_id: string
    provider_config_id?: string
    title?: string
}

export interface SessionResponse {
    session_id: string
    agent_id: string
    state: string
    started_at: string
    devices: string[]
    title?: string | null
    provider_config_id?: string | null
}

export interface SessionListResponse {
    sessions: SessionResponse[]
    total: number
}

export interface AddDeviceRequest {
    device_id: string
}

export interface SuccessResponse {
    success: boolean
    message: string
}

export type ProviderKind =
    | "mock"
    | "openai_compatible"
    | "anthropic"
    | "ollama"

export interface ProviderConfigRecord {
    id: string
    tenant_id: string
    name: string
    provider_kind: ProviderKind
    base_url?: string | null
    model: string
    api_key_env?: string | null
    system_prompt?: string | null
    headers: Record<string, unknown>
    config: Record<string, unknown>
    enabled: boolean
    created_at: string
    updated_at: string
}

export interface ProviderConfigListResponse {
    providers: ProviderConfigRecord[]
    total: number
}

export interface CreateProviderConfigRequest {
    name: string
    provider_kind: ProviderKind
    model: string
    base_url?: string
    api_key_env?: string
    system_prompt?: string
    headers?: Record<string, string>
    config?: Record<string, unknown>
    enabled?: boolean
}

export interface ProviderTestResponse {
    provider_config_id: string
    success: boolean
    message: string
}

export interface ToolDescriptor {
    name: string
    description: string
    input_schema: Record<string, unknown> | unknown
}

export interface ToolCatalogResponse {
    tools: ToolDescriptor[]
    total: number
}

export interface SessionMessageRecord {
    id: string
    session_id: string
    role: string
    content: string
    tool_name?: string | null
    tool_calls?: unknown
    tool_results?: unknown
    provider_response?: unknown
    created_at: string
}

export interface SessionMessageListResponse {
    messages: SessionMessageRecord[]
    total: number
}

export interface ChatCompletionRequest {
    content: string
    provider_config_id?: string
    system_prompt?: string
    enable_tools?: boolean
    max_tool_rounds?: number
}

export interface ExecutedToolCall {
    name: string
    arguments: unknown
    result: unknown
}

export interface ChatCompletionResponse {
    session_id: string
    assistant_message_id: string
    provider_config_id: string
    provider_kind: ProviderKind
    model: string
    reply: string
    tool_results: ExecutedToolCall[]
}

export interface McpRpcRequest {
    jsonrpc: string
    id?: unknown
    method: string
    params?: unknown
}

export interface McpRpcResponse {
    jsonrpc: string
    id?: unknown
    result?: unknown
    error?: {
        code: number
        message: string
    }
}

export interface AdapterInfo {
    adapter_type: string
    name: string
    description: string
    supported_operations: string[]
    status: string
}

export interface AdapterListResponse {
    adapters: AdapterInfo[]
    total: number
}

export interface AdapterTestResponse {
    success: boolean
    message: string
    details?: string | null
}

export type TriggerType =
    | "device_event"
    | "schedule"
    | "manual"
    | "rule_triggered"
    | "webhook"
    | "system_event"

export type ScenarioActionType =
    | "execute_workflow"
    | "evaluate_rule"
    | "send_notification"
    | "custom_action"

export interface ScenarioTriggerCondition {
    field: string
    operator: string
    value: unknown
}

export interface ScenarioTrigger {
    trigger_type: TriggerType
    config: Record<string, unknown>
    conditions: ScenarioTriggerCondition[]
}

export interface ScenarioActionConfig {
    action: ScenarioActionType
    parameters: Record<string, unknown>
    wait: boolean
    timeout_seconds?: number | null
}

export interface Scenario {
    id: string
    name: string
    description?: string | null
    enabled: boolean
    triggers: ScenarioTrigger[]
    actions: ScenarioActionConfig[]
    state: string
    metadata: Record<string, unknown>
    execution_count: number
    last_triggered?: string | null
    last_result?: string | null
    created_at: string
    updated_at: string
}

export interface ScenarioListResponse {
    scenarios: Scenario[]
    total: number
}

export interface ActionExecution {
    action: ScenarioActionType
    parameters: Record<string, unknown>
    result?: unknown
    error?: string | null
    started_at: string
    completed_at?: string | null
}

export interface ScenarioExecution {
    id: string
    scenario_id: string
    trigger: TriggerType
    state: string
    trigger_context: Record<string, unknown>
    actions_executed: ActionExecution[]
    error?: string | null
    started_at: string
    completed_at?: string | null
}

export interface ScenarioExecutionListResponse {
    executions: ScenarioExecution[]
    total: number
}

export interface ExecuteScenarioResponse {
    scenario_id: string
    execution_id: string
    state: string
    actions_executed: number
    started_at: string
    completed_at?: string | null
    result?: string | null
}

export type ConditionMode = "all" | "any"

export type RuleOperator =
    | "equals"
    | "not_equals"
    | "greater_than"
    | "greater_than_or_equal"
    | "less_than"
    | "less_than_or_equal"
    | "contains"
    | "not_contains"
    | "matches"
    | "in"
    | "not_in"

export type RuleActionType =
    | "send_command"
    | "update_config"
    | "send_notification"
    | "trigger_webhook"
    | "log_event"
    | "execute_rule"

export interface RuleCondition {
    field: string
    operator: RuleOperator
    value: unknown
    device_id?: string | null
}

export interface RuleAction {
    action_type: RuleActionType
    device_id?: string | null
    parameters: Record<string, unknown>
}

export interface Rule {
    id: string
    name: string
    description?: string | null
    enabled: boolean
    conditions: RuleCondition[]
    actions: RuleAction[]
    condition_mode: ConditionMode
    priority: number
    cooldown_seconds?: number | null
    last_executed?: string | null
    metadata: Record<string, unknown>
}

export interface RuleListResponse {
    rules: Rule[]
    total: number
}

export interface TriggeredRule {
    id: string
    name: string
    priority: number
    actions_count: number
}

export interface EvaluateRulesResponse {
    evaluated_at: string
    total_triggered: number
    triggered_rules: TriggeredRule[]
    actions_attempted: number
    actions_failed: number
    action_errors: string[]
}

export type WorkflowStepType =
    | "action"
    | "condition"
    | "delay"
    | "parallel"
    | "sequential"
    | "loop"

export interface WorkflowStep {
    id: string
    name: string
    step_type: WorkflowStepType
    config: Record<string, unknown>
    children: WorkflowStep[]
    condition?: string | null
    max_retries: number
    timeout_seconds?: number | null
    on_error: string
}

export interface Workflow {
    id: string
    name: string
    description?: string | null
    version: string
    enabled: boolean
    steps: WorkflowStep[]
    input_schema: Record<string, unknown>
    output_schema: Record<string, unknown>
    metadata: Record<string, unknown>
    created_at: string
    updated_at: string
}

export interface WorkflowListResponse {
    workflows: Workflow[]
    total: number
}

export interface WorkflowExecutionResponse {
    execution_id: string
    workflow_id: string
    state: string
    current_step_index: number
    steps_executed: number
    started_at: string
    completed_at?: string | null
    error?: string | null
}

export interface WorkflowExecutionListResponse {
    executions: WorkflowExecutionResponse[]
    total: number
}

export interface ExecutionProgressResponse {
    execution: WorkflowExecutionResponse
    last_step_state: string
}

export type MediaType = "video" | "audio" | "image" | "document"
export type StreamProtocol = "HLS" | "DASH" | "WebRtc" | "RTMP" | "HTTP"
export type StreamQuality = "auto" | "low" | "medium" | "high" | "fullhd" | "ultrahd"

export interface MediaDimensions {
    width: number
    height: number
}

export interface MediaItem {
    id: string
    filename: string
    media_type: string
    format: string
    mime_type: string
    size_bytes: number
    duration_secs?: number | null
    dimensions?: MediaDimensions | null
    storage_path: string
    url?: string | null
    thumbnail_url?: string | null
    tags: string[]
    status: string
    uploaded_at: string
}

export interface MediaListResponse {
    media_files: MediaItem[]
    total: number
}

export interface StreamStats {
    bytes_sent?: number
    bytes_received?: number
    packets_sent?: number
    packets_received?: number
    bitrate_kbps?: number
    packet_loss_rate?: number
    jitter_ms?: number
    latency_ms?: number
    uptime_secs?: number
}

export interface StreamSessionResponse {
    id: string
    media_id: string
    protocol: string
    quality: string
    state: string
    clients_count: number
    started_at: string
    stream_url?: string | null
    stats: StreamStats
}

export interface BackupTableSummary {
    table: string
    row_count: number
    sampled_rows?: unknown
}

export interface BackupResponse {
    backup_id: string
    created_at: string
    file_path: string
    include_data: boolean
    max_rows_per_table: number
    tables: BackupTableSummary[]
    redis_connected: boolean
    nats_connected: boolean
    warnings: string[]
}

export interface ProbeStatusResponse {
    status: string
}

export interface CleanupExecutionsResponse {
    remaining_executions: number
    cleaned_at: string
}

export type DiscoveryProtocolName = "mqtt" | "modbus" | "opcua" | "mdns" | "upnp"

export interface DiscoveryProtocolDescriptor {
    protocol: DiscoveryProtocolName
    available: boolean
    maturity: string
    description: string
}

export interface DiscoveryProtocolListResponse {
    protocols: DiscoveryProtocolDescriptor[]
    total: number
}

export interface DiscoveryProfileRecord {
    id: string
    tenant_id: string
    name: string
    protocol: DiscoveryProtocolName
    enabled: boolean
    config: Record<string, unknown>
    created_at: string
    updated_at: string
    last_run_at?: string | null
}

export interface DiscoveryProfileListResponse {
    profiles: DiscoveryProfileRecord[]
    total: number
}

export interface CreateDiscoveryProfileRequest {
    name: string
    protocol: DiscoveryProtocolName
    enabled?: boolean
    config: Record<string, unknown>
}

export interface UpdateDiscoveryProfileRequest {
    name: string
    enabled: boolean
    config: Record<string, unknown>
}

export interface DiscoveryRunRecord {
    id: string
    tenant_id: string
    profile_id: string
    protocol: DiscoveryProtocolName
    state: "queued" | "running" | "completed" | "failed" | "cancelled"
    requested_by: string
    started_at?: string | null
    completed_at?: string | null
    summary: Record<string, unknown>
    error?: string | null
    created_at: string
}

export interface DiscoveryRunListResponse {
    runs: DiscoveryRunRecord[]
    total: number
}

export interface DiscoveryScanDispatchResponse {
    run: DiscoveryRunRecord
}

export interface DiscoveryCandidateRecord {
    id: string
    tenant_id: string
    profile_id: string
    run_id: string
    protocol: DiscoveryProtocolName
    dedupe_key: string
    display_name: string
    endpoint: Record<string, unknown>
    identity: Record<string, unknown>
    capabilities: unknown
    metadata: Record<string, unknown>
    raw_payload: unknown
    confidence: number
    approval_state: "new" | "approved" | "ignored" | "registered" | "duplicate" | "error"
    device_id?: string | null
    first_seen_at: string
    last_seen_at: string
}

export interface DiscoveryCandidateListResponse {
    candidates: DiscoveryCandidateRecord[]
    total: number
}

export interface ApproveDiscoveryCandidateRequest {
    device_id?: string
    name?: string
    device_type?: string
    merge_metadata?: Record<string, unknown>
    initial_configuration?: Record<string, unknown>
}

export interface RegisteredDeviceSummary {
    device_id: string
    name: string
    device_type: string
    status: string
    last_seen?: string | null
}

export interface ApprovalResult {
    candidate: DiscoveryCandidateRecord
    device: RegisteredDeviceSummary
    created: boolean
    duplicate: boolean
}
