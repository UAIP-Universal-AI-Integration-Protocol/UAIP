export function parseJsonObject(input: string, fieldName: string): Record<string, unknown> {
    const trimmed = input.trim()
    if (!trimmed) {
        return {}
    }

    const value = JSON.parse(trimmed) as unknown
    if (typeof value !== "object" || value === null || Array.isArray(value)) {
        throw new Error(`${fieldName} must be a JSON object`)
    }

    return value as Record<string, unknown>
}

export function parseJsonValue(input: string): unknown {
    const trimmed = input.trim()
    if (!trimmed) {
        return null
    }

    return JSON.parse(trimmed)
}
