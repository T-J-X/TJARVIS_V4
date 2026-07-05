import { ApiErrorEnvelope, ApiErrorPayload } from "@/app/lib/api/types";

const DEFAULT_ERROR_CODE = "NETWORK_ERROR";
const DEFAULT_ERROR_MESSAGE = "Request failed before receiving an API response.";

function toStringSafe(value: unknown): string {
  if (typeof value === "string") {
    return value;
  }

  if (value == null) {
    return "";
  }

  try {
    return JSON.stringify(value);
  } catch {
    return String(value);
  }
}

export function isApiErrorEnvelope(value: unknown): value is ApiErrorEnvelope {
  if (!value || typeof value !== "object") {
    return false;
  }

  const typed = value as Record<string, unknown>;
  if (!("error" in typed) || typeof typed.error !== "object" || typed.error === null) {
    return false;
  }

  const error = typed.error as Record<string, unknown>;
  return typeof error["code"] === "string" && typeof error["message"] === "string" && "details" in error;
}

export function toApiErrorEnvelope(value: unknown): ApiErrorEnvelope {
  if (isApiErrorEnvelope(value)) {
    const normalized: ApiErrorPayload = {
      code: value.error.code,
      message: value.error.message,
      details: toStringSafe(value.error.details),
    };

    return { error: normalized };
  }

  return {
    error: {
      code: DEFAULT_ERROR_CODE,
      message: DEFAULT_ERROR_MESSAGE,
      details: toStringSafe(value),
    },
  };
}
