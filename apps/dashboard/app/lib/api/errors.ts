import type { ApiErrorEnvelope } from "./types";

export function isApiErrorEnvelope(value: unknown): value is ApiErrorEnvelope {
  if (!value || typeof value !== "object" || Array.isArray(value) || !("error" in value)) {
    return false;
  }
  if (Object.keys(value).length !== 1) return false;
  const error = value.error;
  if (!error || typeof error !== "object" || Array.isArray(error)) {
    return false;
  }
  const fields = error as Record<string, unknown>;
  return Object.keys(fields).length === 3 && typeof fields.code === "string" &&
    typeof fields.message === "string" && typeof fields.details === "string";
}

export function toApiErrorEnvelope(value: unknown): ApiErrorEnvelope {
  if (isApiErrorEnvelope(value)) {
    const { code, message, details } = value.error;
    return { error: { code, message, details } };
  }

  // Never echo unrecognized JSON, raw gateway text or thrown exceptions.
  return {
    error: {
      code: "NETWORK_ERROR",
      message: "The API response could not be verified. Refresh the page and check the server state before retrying.",
      details: "",
    },
  };
}
