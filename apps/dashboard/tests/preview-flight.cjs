const componentType = /^text\/x-component(?:\s*;|\s*$)/i;

// Inspect the exact response before the loopback guard fulfils the request.
// Chromium can discard an intercepted body before response.text() on the
// client side. Retain only the matching request identity, never its body.
function previewFlights(suffix, forbidden) {
  const checked = new WeakSet();
  return {
    async inspect(request, response) {
      if (!new URL(request.url()).pathname.endsWith(suffix) || response.status() !== 200 ||
          !componentType.test(response.headers()["content-type"])) return;
      const body = await response.text();
      if (body.includes("Configuration unavailable") && !forbidden.test(body) &&
          !/NEXT_NOT_FOUND|NEXT_HTTP_ERROR_FALLBACK/.test(body)) checked.add(request);
    },
    verified(response) {
      return checked.has(response.request());
    },
  };
}

module.exports = { componentType, previewFlights };
