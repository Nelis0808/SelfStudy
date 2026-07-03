# =========================================================================
# TOPIC: Hooking in WSGI Middleware
# GROUP: Advanced
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#hooking-in-wsgi-middleware
#
# Flask's "app" object IS a WSGI application. WSGI middleware wraps a
# WSGI application to add cross-cutting behavior (fixing proxy headers,
# enforcing HTTPS, profiling, etc.) BEFORE a request ever reaches your
# routes. To use middleware, wrap app.wsgi_app (not app itself).
# =========================================================================

from flask import Flask
from werkzeug.middleware.proxy_fix import ProxyFix

app = Flask(__name__)

# ProxyFix is a real, commonly used piece of Werkzeug middleware. It
# corrects request.remote_addr and the generated URL scheme/host when
# your app sits behind a reverse proxy (nginx, a load balancer, etc.)
# that sets headers like X-Forwarded-For and X-Forwarded-Proto.
#
# Notice we assign to app.wsgi_app, NOT to "app" itself - "app" needs
# to stay the Flask object so @app.route still works; wsgi_app is the
# actual callable that gets executed for every request, and middleware
# wraps THAT.
app.wsgi_app = ProxyFix(app.wsgi_app, x_for=1, x_proto=1, x_host=1)


@app.route("/")
def index():
    return f"Client believed to be at: {__import__('flask').request.remote_addr}"


# -------------------------------------------------------------------------
# WRITING YOUR OWN MIDDLEWARE (reference example)
# -------------------------------------------------------------------------
# Any WSGI middleware is just a callable that wraps another WSGI app.
# Here is a minimal custom example that logs every path before passing
# the request through to Flask:
#
#     class SimpleLoggingMiddleware:
#         def __init__(self, wsgi_app):
#             self.wsgi_app = wsgi_app
#
#         def __call__(self, environ, start_response):
#             print("Incoming path:", environ.get("PATH_INFO"))
#             return self.wsgi_app(environ, start_response)
#
#     app.wsgi_app = SimpleLoggingMiddleware(app.wsgi_app)
#
# Run with:
#     $ flask --app advanced_07_hooking_in_wsgi_middleware run
