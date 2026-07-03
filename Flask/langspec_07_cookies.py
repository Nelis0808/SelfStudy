# =========================================================================
# TOPIC: Cookies
# GROUP: Language specifics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#cookies
#
# Cookies let the server store small pieces of data on the client that
# come back with every subsequent request. Flask exposes reading
# cookies via request.cookies, and setting cookies via a method on the
# RESPONSE object, resp.set_cookie(...).
# =========================================================================

from flask import Flask, request, make_response

app = Flask(__name__)


@app.route("/")
def index():
    # request.cookies is a dict-like object of everything the browser
    # sent back. Use .get(key) rather than cookies[key] so a missing
    # cookie (e.g. a first-time visitor) doesn't raise a KeyError.
    username = request.cookies.get("username")
    if username:
        return f"Welcome back, {username}! (from a cookie)"
    return "No username cookie set yet. Visit /set-username/yourname"


@app.route("/set-username/<name>")
def set_username(name):
    # Cookies are set on a RESPONSE object, not on the request. Since
    # view functions normally just return a string, Flask converts
    # that into a response object behind the scenes - here we do it
    # explicitly with make_response() so we can call set_cookie() on
    # the result before returning it (see advanced_02_about_responses.py
    # for more on make_response()).
    resp = make_response(f"Cookie set! username={name}")
    resp.set_cookie("username", name)
    return resp


# -------------------------------------------------------------------------
# A NOTE ON SESSIONS
# -------------------------------------------------------------------------
# If you want to store data that must not be tampered with by the
# visitor (e.g. "is this user logged in"), do NOT roll your own raw
# cookie logic - use Flask's "session" object instead, which signs the
# cookie cryptographically on top of everything shown here. See
# advanced_04_sessions.py.
#
# Run with:
#     $ flask --app langspec_07_cookies run
#
#   GET /set-username/alice -> sets a "username" cookie to "alice"
#   GET /                   -> "Welcome back, alice! (from a cookie)"
