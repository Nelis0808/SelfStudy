## 200 OK
**Meaning:** URL exists and responded successfully.

## 301 Moved Permanently
**Meaning:** URL permanently redirects to another URL.
**Fix:** Use `requests.head(url, allow_redirects=True)`.

## 302 Found
**Meaning:** Temporary redirect.
**Fix:** Follow redirects with `allow_redirects=True`.

## 303 See Other
**Meaning:** Redirect to another page after processing.
**Fix:** Follow redirects.

## 307 Temporary Redirect
**Meaning:** Temporary redirect preserving HTTP method.
**Fix:** Follow redirects.

## 308 Permanent Redirect
**Meaning:** Permanent redirect preserving HTTP method.
**Fix:** Follow redirects.

## 400 Bad Request
**Meaning:** Server rejected malformed request.
**Fix:** Verify URL format.

## 401 Unauthorized
**Meaning:** Authentication required.
**Fix:** Supply credentials or tokens.

## 403 Forbidden
**Meaning:** Access denied.
**Common causes:**
- Anti-bot protection
- Missing User-Agent
- IP blocked
**Fix:** Add browser-like headers.

## 404 Not Found
**Meaning:** Resource does not exist.
**Fix:** Check URL.

## 405 Method Not Allowed
**Meaning:** Server does not support HEAD requests.
**Fix:** Fall back to GET requests.

## 408 Request Timeout
**Meaning:** Server took too long to respond.
**Fix:** Increase timeout or retry.

## 429 Too Many Requests
**Meaning:** Rate limited.
**Fix:** Slow down requests and add delays.

## 500 Internal Server Error
**Meaning:** Server-side problem.
**Fix:** Retry later.

## 502 Bad Gateway
**Meaning:** Upstream server issue.
**Fix:** Retry later.

## 503 Service Unavailable
**Meaning:** Service temporarily unavailable.
**Fix:** Retry later.

## 504 Gateway Timeout
**Meaning:** Upstream timeout.
**Fix:** Retry later.

## requests.exceptions.Timeout
**Meaning:** Request exceeded timeout.
**Fix:** Increase timeout.

## requests.exceptions.ConnectionError
**Meaning:** Could not connect.
**Possible causes:**
- DNS failure
- Internet issue
- Server offline
**Fix:** Retry or verify connectivity.

## requests.exceptions.SSLError
**Meaning:** TLS/SSL certificate issue.
**Fix:** Verify certificate.

## requests.exceptions.TooManyRedirects
**Meaning:** Redirect loop detected.
**Fix:** Inspect redirect chain.

## requests.exceptions.InvalidURL
**Meaning:** URL is malformed.
**Fix:** Validate URL before requesting.

## Notes
A **302 Redirect is not necessarily a bad URL**. It often means the URL is valid and redirects elsewhere.