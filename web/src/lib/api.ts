export type TenantRecord = {
  id: string;
  slug: string;
  name: string;
  status: "active" | "suspended" | "archived";
  settings: Record<string, unknown>;
  created_at: string;
};

type TenantListResponse = {
  tenants: TenantRecord[];
  total: number;
};

export type DashboardSnapshot = {
  tenants: TenantRecord[];
  summary: {
    activeTenants: number;
    suspendedTenants: number;
    archivedTenants: number;
  };
  source: "api" | "fallback";
};

export type ApiResponse<T> = {
  data: T;
  status: number;
  headers: Headers;
};

export class ApiError extends Error {
  status: number;
  data: unknown;

  constructor(message: string, status: number, data: unknown) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.data = data;
  }
}

const AUTH_STORAGE_KEY = "uaip-auth-storage";

const fallbackTenants: TenantRecord[] = [
  {
    id: "00000000-0000-0000-0000-000000000001",
    slug: "default",
    name: "Default Tenant",
    status: "active",
    settings: { bootstrap: true, region: "eu-west" },
    created_at: "2026-01-01T08:00:00Z",
  },
  {
    id: "7c1f6d6a-a178-4d91-9978-fef6c6cae408",
    slug: "acme-industries",
    name: "Acme Industries",
    status: "active",
    settings: { region: "us-east", automation_profile: "factory" },
    created_at: "2026-02-10T14:22:00Z",
  },
  {
    id: "4fd0e185-5fd6-4c04-a8be-6cc45d9c3be1",
    slug: "north-line-labs",
    name: "North Line Labs",
    status: "suspended",
    settings: { region: "eu-central", review_required: true },
    created_at: "2026-02-24T09:15:00Z",
  },
];

function createSummary(tenants: TenantRecord[]) {
  return {
    activeTenants: tenants.filter((tenant) => tenant.status === "active").length,
    suspendedTenants: tenants.filter((tenant) => tenant.status === "suspended").length,
    archivedTenants: tenants.filter((tenant) => tenant.status === "archived").length,
  };
}

function getApiBaseUrl() {
  return process.env.NEXT_PUBLIC_API_BASE_URL?.replace(/\/$/, "") ?? "http://localhost:8443";
}

function resolveApiUrl(path: string) {
  if (/^https?:\/\//.test(path)) {
    return path;
  }

  const normalizedPath = path.startsWith("/") ? path : `/${path}`;
  return `${getApiBaseUrl()}${normalizedPath}`;
}

function getStoredToken() {
  if (typeof window === "undefined") {
    return null;
  }

  try {
    const raw = window.localStorage.getItem(AUTH_STORAGE_KEY);
    if (!raw) {
      return null;
    }

    const parsed = JSON.parse(raw) as { state?: { token?: unknown } };
    return typeof parsed.state?.token === "string" ? parsed.state.token : null;
  } catch {
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function getMessageFromPayload(payload: unknown) {
  if (!isRecord(payload)) {
    return undefined;
  }

  for (const key of ["message", "error", "detail"]) {
    const value = payload[key];
    if (typeof value === "string" && value.trim()) {
      return value;
    }
  }

  return undefined;
}

async function parseResponseBody(response: Response): Promise<unknown> {
  if (response.status === 204) {
    return null;
  }

  const contentType = response.headers.get("content-type") ?? "";
  if (contentType.includes("application/json")) {
    return response.json();
  }

  const text = await response.text();
  return text || null;
}

function serializeBody(body: unknown) {
  if (body === undefined || body === null) {
    return undefined;
  }

  if (typeof FormData !== "undefined" && body instanceof FormData) {
    return body;
  }

  return JSON.stringify(body);
}

async function request<T>(path: string, init: RequestInit = {}): Promise<ApiResponse<T>> {
  const headers = new Headers(init.headers);
  const token = getStoredToken();
  const body = init.body;
  const isFormData = typeof FormData !== "undefined" && body instanceof FormData;

  if (!headers.has("Accept")) {
    headers.set("Accept", "application/json");
  }

  if (body !== undefined && body !== null && !isFormData && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }

  if (token && !headers.has("Authorization")) {
    headers.set("Authorization", `Bearer ${token}`);
  }

  const response = await fetch(resolveApiUrl(path), {
    ...init,
    headers,
    cache: init.cache ?? "no-store",
  });

  const data = await parseResponseBody(response);

  if (!response.ok) {
    throw new ApiError(
      getMessageFromPayload(data) ?? `Request failed with status ${response.status}`,
      response.status,
      data,
    );
  }

  return {
    data: data as T,
    status: response.status,
    headers: response.headers,
  };
}

export function getApiErrorMessage(error: unknown, fallback: string) {
  if (error instanceof ApiError) {
    return getMessageFromPayload(error.data) ?? error.message ?? fallback;
  }

  if (error instanceof Error && error.message.trim()) {
    return error.message;
  }

  return fallback;
}

const api = {
  get<T>(path: string, init?: Omit<RequestInit, "method" | "body">) {
    return request<T>(path, {
      ...init,
      method: "GET",
    });
  },
  post<T>(path: string, body?: unknown, init?: Omit<RequestInit, "method" | "body">) {
    return request<T>(path, {
      ...init,
      method: "POST",
      body: serializeBody(body),
    });
  },
  put<T>(path: string, body?: unknown, init?: Omit<RequestInit, "method" | "body">) {
    return request<T>(path, {
      ...init,
      method: "PUT",
      body: serializeBody(body),
    });
  },
  delete<T>(path: string, init?: Omit<RequestInit, "method" | "body">) {
    return request<T>(path, {
      ...init,
      method: "DELETE",
    });
  },
};

export async function getDashboardSnapshot(): Promise<DashboardSnapshot> {
  try {
    const response = await fetch(`${getApiBaseUrl()}/api/v1/tenants`, {
      headers: {
        Accept: "application/json",
      },
      cache: "no-store",
    });

    if (!response.ok) {
      throw new Error(`Tenant API returned ${response.status}`);
    }

    const payload = (await response.json()) as TenantListResponse;
    return {
      tenants: payload.tenants,
      summary: createSummary(payload.tenants),
      source: "api",
    };
  } catch {
    return {
      tenants: fallbackTenants,
      summary: createSummary(fallbackTenants),
      source: "fallback",
    };
  }
}

export default api;
