# =========================================================================
# TOPIC: URL Building
# GROUP: Syntax
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#url-building
#
# Instead of hard-coding URL strings, Flask lets you build them from the
# NAME of the view function using url_for(). This is more maintainable
# because if you ever change a route's URL, every url_for() call that
# points at that function keeps working without edits.
# =========================================================================

from flask import Flask, url_for

app = Flask(__name__)


@app.route("/")
def index():
    return "index"


@app.route("/login")
def login():
    return "login"


@app.route("/user/<username>")
def profile(username):
    return f"{username}'s profile"


# -------------------------------------------------------------------------
# WHY USE url_for() INSTEAD OF HARD-CODING URLS?
# -------------------------------------------------------------------------
# 1. Reversing (building from a name) is often more descriptive than a
#    raw path string.
# 2. You can change a URL in one place (the @app.route line) instead of
#    hunting down every hard-coded copy of it.
# 3. url_for() escapes special characters in the URL for you.
# 4. The generated paths are always absolute, avoiding surprises from
#    relative paths in the browser.
# 5. If the app is mounted somewhere other than "/", e.g.
#    "/myapplication", url_for() adjusts automatically.
#
# test_request_context() below makes Flask behave as though it is
# handling a real request even though we are just running a plain
# Python script - this is what lets url_for() work outside of an actual
# HTTP request (see langspec_03_context_locals.py for more on this).
with app.test_request_context():
    print(url_for("index"))
    print(url_for("login"))
    # Extra keyword arguments that do NOT correspond to a variable part
    # of the rule are appended as a query string instead.
    # next is unknown so it is a query parameter.
    """ @app.route("/search")
        def search():
            q    = request.args.get("q")
            page = request.args.get("page")
            sort = request.args.get("sort")

            return f"{q}, {page}, {sort}"
    """
    print(url_for("login", next="unknown"))
    # Keyword arguments that DO match a <variable> in the rule fill in
    # that part of the URL, safely escaped.
    print(url_for("profile", username="John Doe"))

# Expected output when you run:
#     $ python syntax_04_url_building.py
#
#     /
#     /login
#     /login?next=unknown
#     /user/John%20Doe
