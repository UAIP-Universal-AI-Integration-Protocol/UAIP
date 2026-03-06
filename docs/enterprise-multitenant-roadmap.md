# UAIP Enterprise Multi-Tenant Roadmap

## Implemented Foundation (Current Delivery)

### 1. Data Model and Migration
- Added `migrations/011_multitenancy_foundation.sql`.
- Introduced:
  - `tenants`
  - `tenant_memberships`
  - `tenant_id` on critical domain/audit/runtime tables
- Added backfill, defaults, indexes, and baseline constraints.

### 2. Security Context
- Added `RequestContext` (`crates/uaip-hub/src/request_context.rs`) extracted from JWT + `X-Tenant-ID`.
- Auth middleware now injects tenant-aware context into request extensions.

### 3. Auth Flows
- Register/login/refresh now tenant-aware.
- Issued JWT scopes include tenant and entity context:
  - `tenant:<uuid>`
  - `entity:user|ai_agent`
- Audit writes include `tenant_id`.

### 4. Tenant API
- Added tenant handlers:
  - `GET /api/v1/tenants`
  - `POST /api/v1/tenants`
  - `GET /api/v1/tenants/:id`

### 5. User/Device Isolation
- User handlers now enforce:
  - tenant filter in SQL
  - permission check (`user:manage` or admin)
  - tenant membership synchronization
- Device handlers now enforce tenant filters on core operations and command/telemetry writes.

### 6. Web Console (Enterprise Base)
- Added `/console` application with:
  - `/console/login` tenant-aware auth
  - `/console` dashboard
  - `/console/users`
  - `/console/devices`
  - `/console/automation`
- Added shared API/session client utilities with bearer + `X-Tenant-ID` propagation.

## Next Execution Blocks

### Block A: Full Tenant Propagation
- Apply explicit tenant filtering to all remaining automation/scenario/workflow/adapters queries.
- Add tenant guards to every handler that mutates or reads tenant data.

### Block B: Enterprise RBAC v2
- Replace scope-only checks by DB-backed role/permission checks per tenant.
- Introduce tenant custom roles and permission management endpoints.

### Block C: Operational Hardening
- Add e2e tests for:
  - cross-tenant data isolation
  - role-based denial paths
  - tenant bootstrap and onboarding
- Add audit dashboards and alert rules for unauthorized access attempts.

### Block D: Product Completion
- Console CRUD for tenants, rules, workflows, executions, memberships, and audit trails.
- SSO/OIDC integration and service-account lifecycle management.
